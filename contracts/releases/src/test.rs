#![cfg(test)]
extern crate std;

use super::*;
use gitmoon_registry::{Registry, RegistryClient as RegClient};
use soroban_sdk::{
    testutils::{Address as _, AuthorizedFunction, AuthorizedInvocation, MockAuth, MockAuthInvoke},
    IntoVal, Symbol,
};

struct T {
    env: Env,
    reg: RegClient<'static>,
    rel: ReleasesClient<'static>,
    alice: Address,
    repo: String,
}

fn setup() -> T {
    let env = Env::default();
    let admin = Address::generate(&env);
    let reg_id = env.register(Registry, (admin.clone(),));
    let rel_id = env.register(Releases, (admin.clone(), reg_id.clone()));
    let reg = RegClient::new(&env, &reg_id);
    let rel = ReleasesClient::new(&env, &rel_id);
    let alice = Address::generate(&env);
    let repo = String::from_str(&env, "kuboprotocol/gitmoon");
    env.mock_all_auths();
    reg.register(&repo, &alice);
    T { env, reg, rel, alice, repo }
}

fn h(env: &Env, b: u8) -> BytesN<32> {
    BytesN::from_array(env, &[b; 32])
}

#[test]
fn publish_records_cross_contract_auth_tree() {
    let t = setup();
    let env = &t.env;
    let v = String::from_str(env, "v1.0.0");
    t.rel.publish(&t.alice, &t.repo, &v, &h(env, 7));

    // The maintainer's single signature covers releases.publish AND the nested
    // registry.assert_maintainer call made by the releases contract.
    assert_eq!(
        env.auths(),
        std::vec![(
            t.alice.clone(),
            AuthorizedInvocation {
                function: AuthorizedFunction::Contract((
                    t.rel.address.clone(),
                    Symbol::new(env, "publish"),
                    (t.alice.clone(), t.repo.clone(), v.clone(), h(env, 7)).into_val(env),
                )),
                sub_invocations: std::vec![AuthorizedInvocation {
                    function: AuthorizedFunction::Contract((
                        t.reg.address.clone(),
                        Symbol::new(env, "assert_maintainer"),
                        (t.repo.clone(), t.alice.clone()).into_val(env),
                    )),
                    sub_invocations: std::vec![],
                }],
            }
        )]
    );
    assert!(t.rel.verify(&t.repo, &v, &h(env, 7)));
    assert!(!t.rel.verify(&t.repo, &v, &h(env, 8)));
    assert!(t.rel.is_published(&t.repo, &v));
    let r = t.rel.get_release(&t.repo, &v).unwrap();
    assert_eq!(r.publisher, t.alice);
    assert_eq!(t.rel.latest(&t.repo).unwrap().version, v);
    assert_eq!(t.rel.versions(&t.repo).len(), 1);
    assert_eq!(t.rel.registry(), t.reg.address);
}

#[test]
fn exact_auth_tree_with_nested_call_succeeds() {
    let t = setup();
    let env = &t.env;
    let v = String::from_str(env, "v2");
    t.rel
        .mock_auths(&[MockAuth {
            address: &t.alice,
            invoke: &MockAuthInvoke {
                contract: &t.rel.address,
                fn_name: "publish",
                args: (t.alice.clone(), t.repo.clone(), v.clone(), h(env, 1)).into_val(env),
                sub_invokes: &[MockAuthInvoke {
                    contract: &t.reg.address,
                    fn_name: "assert_maintainer",
                    args: (t.repo.clone(), t.alice.clone()).into_val(env),
                    sub_invokes: &[],
                }],
            },
        }])
        .publish(&t.alice, &t.repo, &v, &h(env, 1));
    assert!(t.rel.is_published(&t.repo, &v));
}

#[test]
fn signature_without_nested_registry_call_is_rejected() {
    let t = setup();
    let env = &t.env;
    let v = String::from_str(env, "v3");
    // alice authorizes publish but NOT the nested registry check -> host rejects.
    let res = t
        .rel
        .mock_auths(&[MockAuth {
            address: &t.alice,
            invoke: &MockAuthInvoke {
                contract: &t.rel.address,
                fn_name: "publish",
                args: (t.alice.clone(), t.repo.clone(), v.clone(), h(env, 1)).into_val(env),
                sub_invokes: &[],
            },
        }])
        .try_publish(&t.alice, &t.repo, &v, &h(env, 1));
    assert!(res.is_err());
    assert!(!t.rel.is_published(&t.repo, &v));
}

#[test]
fn non_maintainer_cannot_publish() {
    let t = setup();
    let env = &t.env;
    let mallory = Address::generate(env);
    let v = String::from_str(env, "v1");
    // Even with every signature mocked, the registry says "not maintainer".
    let res = t.rel.try_publish(&mallory, &t.repo, &v, &h(env, 9));
    assert!(res.is_err());
    // Unregistered repo
    let res = t
        .rel
        .try_publish(&t.alice, &String::from_str(env, "x/y"), &v, &h(env, 9));
    assert!(res.is_err());
}

#[test]
fn versions_are_immutable() {
    let t = setup();
    let env = &t.env;
    let v = String::from_str(env, "v1");
    t.rel.publish(&t.alice, &t.repo, &v, &h(env, 1));
    assert_eq!(
        t.rel.try_publish(&t.alice, &t.repo, &v, &h(env, 2)),
        Err(Ok(ReleasesError::VersionExists.into()))
    );
    assert_eq!(
        t.rel.try_publish(&t.alice, &t.repo, &String::from_str(env, ""), &h(env, 2)),
        Err(Ok(ReleasesError::InvalidVersion.into()))
    );
    assert!(t.rel.verify(&t.repo, &v, &h(env, 1)));
}

#[test]
fn maintainer_transfer_in_registry_propagates() {
    let t = setup();
    let env = &t.env;
    let bob = Address::generate(env);
    t.reg.transfer_maintainer(&t.repo, &bob);
    // old maintainer is locked out, new one can publish -- no change in releases needed
    assert!(t
        .rel
        .try_publish(&t.alice, &t.repo, &String::from_str(env, "v9"), &h(env, 1))
        .is_err());
    t.rel
        .publish(&bob, &t.repo, &String::from_str(env, "v9"), &h(env, 1));
    assert_eq!(t.rel.latest(&t.repo).unwrap().publisher, bob);
}
