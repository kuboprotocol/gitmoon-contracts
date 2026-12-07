#![cfg(test)]
extern crate std;

use super::*;
use soroban_sdk::{
    testutils::{Address as _, AuthorizedFunction, AuthorizedInvocation, MockAuth, MockAuthInvoke},
    IntoVal, Symbol,
};

fn setup() -> (Env, RegistryClient<'static>, Address) {
    let env = Env::default();
    let admin = Address::generate(&env);
    let id = env.register(Registry, (admin.clone(),));
    let client = RegistryClient::new(&env, &id);
    (env, client, admin)
}

#[test]
fn register_and_read() {
    let (env, r, admin) = setup();
    env.mock_all_auths();
    let alice = Address::generate(&env);
    let repo = String::from_str(&env, "kuboprotocol/gitmoon");

    r.register(&repo, &alice);

    // alice signed exactly register(repo, alice)
    assert_eq!(
        env.auths(),
        std::vec![(
            alice.clone(),
            AuthorizedInvocation {
                function: AuthorizedFunction::Contract((
                    r.address.clone(),
                    Symbol::new(&env, "register"),
                    (repo.clone(), alice.clone()).into_val(&env),
                )),
                sub_invocations: std::vec![],
            }
        )]
    );
    assert_eq!(r.maintainer(&repo), alice);
    assert!(r.is_registered(&repo));
    assert!(r.is_maintainer(&repo, &alice));
    assert_eq!(r.repo_count(), 1);
    assert_eq!(r.admin(), admin);
    assert_eq!(r.get_repo(&repo).unwrap().maintainer, alice);
    assert!(r.get_repo(&String::from_str(&env, "nope/nope")).is_none());
}

#[test]
fn duplicate_and_invalid() {
    let (env, r, _) = setup();
    env.mock_all_auths();
    let alice = Address::generate(&env);
    let repo = String::from_str(&env, "a/b");
    r.register(&repo, &alice);
    assert_eq!(
        r.try_register(&repo, &alice),
        Err(Ok(RegistryError::AlreadyRegistered.into()))
    );
    assert_eq!(
        r.try_register(&String::from_str(&env, ""), &alice),
        Err(Ok(RegistryError::InvalidSlug.into()))
    );
    assert_eq!(
        r.try_maintainer(&String::from_str(&env, "x/y")),
        Err(Ok(RegistryError::NotRegistered.into()))
    );
}

#[test]
fn register_requires_maintainer_signature() {
    let (env, r, _) = setup();
    let alice = Address::generate(&env);
    let mallory = Address::generate(&env);
    let repo = String::from_str(&env, "a/b");
    // mallory signs, but tries to register the repo in alice's name
    let res = r
        .mock_auths(&[MockAuth {
            address: &mallory,
            invoke: &MockAuthInvoke {
                contract: &r.address,
                fn_name: "register",
                args: (repo.clone(), alice.clone()).into_val(&env),
                sub_invokes: &[],
            },
        }])
        .try_register(&repo, &alice);
    assert!(res.is_err());
    assert!(!r.is_registered(&repo));
}

#[test]
fn transfer_needs_both_signatures() {
    let (env, r, _) = setup();
    env.mock_all_auths();
    let alice = Address::generate(&env);
    let bob = Address::generate(&env);
    let repo = String::from_str(&env, "a/b");
    r.register(&repo, &alice);
    r.transfer_maintainer(&repo, &bob);
    let auths = env.auths();
    assert_eq!(auths.len(), 2);
    assert_eq!(auths[0].0, alice);
    assert_eq!(auths[1].0, bob);
    assert_eq!(r.maintainer(&repo), bob);
    assert!(!r.is_maintainer(&repo, &alice));
    assert_eq!(
        r.try_transfer_maintainer(&repo, &bob),
        Err(Ok(RegistryError::SameMaintainer.into()))
    );
}

#[test]
fn transfer_without_current_maintainer_fails() {
    let (env, r, _) = setup();
    let alice = Address::generate(&env);
    let bob = Address::generate(&env);
    let repo = String::from_str(&env, "a/b");
    env.mock_all_auths();
    r.register(&repo, &alice);
    // only bob signs
    let res = r
        .mock_auths(&[MockAuth {
            address: &bob,
            invoke: &MockAuthInvoke {
                contract: &r.address,
                fn_name: "transfer_maintainer",
                args: (repo.clone(), bob.clone()).into_val(&env),
                sub_invokes: &[],
            },
        }])
        .try_transfer_maintainer(&repo, &bob);
    assert!(res.is_err());
    assert_eq!(r.maintainer(&repo), alice);
}

#[test]
fn assert_maintainer_rejects_others() {
    let (env, r, _) = setup();
    env.mock_all_auths();
    let alice = Address::generate(&env);
    let bob = Address::generate(&env);
    let repo = String::from_str(&env, "a/b");
    r.register(&repo, &alice);
    r.assert_maintainer(&repo, &alice);
    assert_eq!(
        r.try_assert_maintainer(&repo, &bob),
        Err(Ok(RegistryError::NotMaintainer.into()))
    );
}

#[test]
fn upgrade_is_admin_only() {
    let (env, r, _) = setup();
    let hash = BytesN::from_array(&env, &[0u8; 32]);
    // no auth mocked -> must fail before touching the code
    assert!(r.try_upgrade(&hash).is_err());
}
