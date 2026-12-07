#![cfg(test)]
extern crate std;

use super::*;
use gitmoon_registry::{Registry, RegistryClient as RegClient};
use gitmoon_releases::{Releases, ReleasesClient as RelClient};
use soroban_sdk::{
    testutils::{Address as _, AuthorizedFunction, Events as _, MockAuth, MockAuthInvoke},
    token::{StellarAssetClient, TokenClient},
    IntoVal, Symbol,
};

struct T {
    env: Env,
    reg: RegClient<'static>,
    rel: RelClient<'static>,
    rw: RewardsClient<'static>,
    usdc: TokenClient<'static>,
    alice: Address, // maintainer
    funder: Address,
    carol: Address, // contributor
    repo: String,
    v1: String,
}

/// Deploys in the same order Caatinga does (registry -> releases -> rewards),
/// with a Stellar Asset Contract standing in for USDC.
fn setup() -> T {
    let env = Env::default();
    env.mock_all_auths();
    let admin = Address::generate(&env);
    let issuer = Address::generate(&env);
    let sac = env.register_stellar_asset_contract_v2(issuer.clone());
    let usdc = TokenClient::new(&env, &sac.address());
    let usdc_admin = StellarAssetClient::new(&env, &sac.address());

    let reg_id = env.register(Registry, (admin.clone(),));
    let rel_id = env.register(Releases, (admin.clone(), reg_id.clone()));
    let rw_id = env.register(
        Rewards,
        (admin.clone(), reg_id.clone(), rel_id.clone(), sac.address()),
    );
    let reg = RegClient::new(&env, &reg_id);
    let rel = RelClient::new(&env, &rel_id);
    let rw = RewardsClient::new(&env, &rw_id);

    let alice = Address::generate(&env);
    let funder = Address::generate(&env);
    let carol = Address::generate(&env);
    let repo = String::from_str(&env, "kuboprotocol/gitmoon");
    let v1 = String::from_str(&env, "v1.0.0");
    reg.register(&repo, &alice);
    rel.publish(&alice, &repo, &v1, &BytesN::from_array(&env, &[1; 32]));
    usdc_admin.mint(&funder, &1_000_0000000); // 1,000 USDC (7 decimals)

    T { env, reg, rel, rw, usdc, alice, funder, carol, repo, v1 }
}

#[test]
fn full_flow_registry_releases_rewards() {
    let t = setup();
    assert_eq!(t.rw.fund(&t.funder, &t.repo, &500_0000000), 500_0000000);
    assert_eq!(t.usdc.balance(&t.rw.address), 500_0000000);
    assert_eq!(t.usdc.balance(&t.funder), 500_0000000);

    let left = t.rw.pay(&t.alice, &t.repo, &t.carol, &120_0000000, &t.v1);
    // Capture the auth tree of the payout before any other call replaces it.
    let auths = t.env.auths();
    assert_eq!(left, 380_0000000);
    assert_eq!(t.usdc.balance(&t.carol), 120_0000000);
    assert_eq!(t.rw.balance(&t.repo), 380_0000000);
    assert_eq!(t.rw.total_paid(&t.repo), 120_0000000);
    assert_eq!(t.rw.earned(&t.carol), 120_0000000);

    // auth tree for the payout: rewards.pay -> registry.assert_maintainer
    assert_eq!(auths.len(), 1);
    let (who, inv) = &auths[0];
    assert_eq!(who, &t.alice);
    match &inv.function {
        AuthorizedFunction::Contract((c, f, _)) => {
            assert_eq!(c, &t.rw.address);
            assert_eq!(f, &Symbol::new(&t.env, "pay"));
        }
        _ => panic!("unexpected"),
    }
    assert_eq!(inv.sub_invocations.len(), 1);
    match &inv.sub_invocations[0].function {
        AuthorizedFunction::Contract((c, f, _)) => {
            assert_eq!(c, &t.reg.address);
            assert_eq!(f, &Symbol::new(&t.env, "assert_maintainer"));
        }
        _ => panic!("unexpected"),
    }
}

#[test]
fn pay_emits_event() {
    let t = setup();
    t.rw.fund(&t.funder, &t.repo, &10_0000000);
    t.rw.pay(&t.alice, &t.repo, &t.carol, &1_0000000, &t.v1);
    let all = t.env.events().all();
    let dbg = std::format!("{:?}", all);
    assert!(dbg.contains("contributor_paid"));
}

#[test]
fn only_registry_maintainer_can_pay() {
    let t = setup();
    t.rw.fund(&t.funder, &t.repo, &100_0000000);
    let mallory = Address::generate(&t.env);
    assert!(t
        .rw
        .try_pay(&mallory, &t.repo, &mallory, &1_0000000, &t.v1)
        .is_err());
    assert_eq!(t.rw.balance(&t.repo), 100_0000000);
}

#[test]
fn payout_signature_must_cover_nested_registry_check() {
    let t = setup();
    t.rw.fund(&t.funder, &t.repo, &100_0000000);
    let env = &t.env;
    let amount: i128 = 5_0000000;
    // Signed pay() but not the nested registry.assert_maintainer -> rejected.
    let bad = t
        .rw
        .mock_auths(&[MockAuth {
            address: &t.alice,
            invoke: &MockAuthInvoke {
                contract: &t.rw.address,
                fn_name: "pay",
                args: (t.alice.clone(), t.repo.clone(), t.carol.clone(), amount, t.v1.clone())
                    .into_val(env),
                sub_invokes: &[],
            },
        }])
        .try_pay(&t.alice, &t.repo, &t.carol, &amount, &t.v1);
    assert!(bad.is_err());
    // Exact tree -> accepted.
    t.rw.mock_auths(&[MockAuth {
        address: &t.alice,
        invoke: &MockAuthInvoke {
            contract: &t.rw.address,
            fn_name: "pay",
            args: (t.alice.clone(), t.repo.clone(), t.carol.clone(), amount, t.v1.clone())
                .into_val(env),
            sub_invokes: &[MockAuthInvoke {
                contract: &t.reg.address,
                fn_name: "assert_maintainer",
                args: (t.repo.clone(), t.alice.clone()).into_val(env),
                sub_invokes: &[],
            }],
        },
    }])
    .pay(&t.alice, &t.repo, &t.carol, &amount, &t.v1);
    assert_eq!(t.usdc.balance(&t.carol), amount);
}

#[test]
fn payout_requires_published_release() {
    let t = setup();
    t.rw.fund(&t.funder, &t.repo, &100_0000000);
    assert_eq!(
        t.rw.try_pay(&t.alice, &t.repo, &t.carol, &1, &String::from_str(&t.env, "v9.9.9")),
        Err(Ok(RewardsError::ReleaseNotPublished.into()))
    );
}

#[test]
fn cannot_overdraw_or_pay_zero() {
    let t = setup();
    t.rw.fund(&t.funder, &t.repo, &10);
    assert_eq!(
        t.rw.try_pay(&t.alice, &t.repo, &t.carol, &11, &t.v1),
        Err(Ok(RewardsError::InsufficientBalance.into()))
    );
    assert_eq!(
        t.rw.try_pay(&t.alice, &t.repo, &t.carol, &0, &t.v1),
        Err(Ok(RewardsError::InvalidAmount.into()))
    );
    assert_eq!(t.usdc.balance(&t.carol), 0);
}

#[test]
fn pools_are_isolated_per_repo() {
    let t = setup();
    let bob = Address::generate(&t.env);
    let other = String::from_str(&t.env, "bob/other");
    t.reg.register(&other, &bob);
    t.rel.publish(&bob, &other, &t.v1, &BytesN::from_array(&t.env, &[2; 32]));
    t.rw.fund(&t.funder, &t.repo, &50);
    t.rw.fund(&t.funder, &other, &5);
    // bob can only spend his own pool
    assert!(t.rw.try_pay(&bob, &t.repo, &bob, &1, &t.v1).is_err());
    assert_eq!(
        t.rw.try_pay(&bob, &other, &bob, &6, &t.v1),
        Err(Ok(RewardsError::InsufficientBalance.into()))
    );
    t.rw.pay(&bob, &other, &bob, &5, &t.v1);
    assert_eq!(t.rw.balance(&t.repo), 50);
    assert_eq!(t.rw.balance(&other), 0);
}

#[test]
fn fund_rejects_unregistered_repo_and_bad_amount() {
    let t = setup();
    assert_eq!(
        t.rw.try_fund(&t.funder, &String::from_str(&t.env, "ghost/repo"), &1),
        Err(Ok(RewardsError::RepoNotRegistered.into()))
    );
    assert_eq!(
        t.rw.try_fund(&t.funder, &t.repo, &-1),
        Err(Ok(RewardsError::InvalidAmount.into()))
    );
}

#[test]
fn fund_fails_without_tokens_and_credits_nothing() {
    let t = setup();
    let broke = Address::generate(&t.env);
    assert!(t.rw.try_fund(&broke, &t.repo, &1).is_err());
    assert_eq!(t.rw.balance(&t.repo), 0);
}

#[test]
fn maintainer_transfer_moves_payout_rights() {
    let t = setup();
    t.rw.fund(&t.funder, &t.repo, &100);
    let bob = Address::generate(&t.env);
    t.reg.transfer_maintainer(&t.repo, &bob);
    assert!(t.rw.try_pay(&t.alice, &t.repo, &t.carol, &1, &t.v1).is_err());
    t.rw.pay(&bob, &t.repo, &t.carol, &1, &t.v1);
    assert_eq!(t.usdc.balance(&t.carol), 1);
}

#[test]
fn wiring_is_readable() {
    let t = setup();
    assert_eq!(t.rw.registry(), t.reg.address);
    assert_eq!(t.rw.releases(), t.rel.address);
    assert_eq!(t.rw.token(), t.usdc.address);
}
