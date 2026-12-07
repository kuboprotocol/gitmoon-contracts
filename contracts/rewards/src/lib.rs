#![no_std]
//! GitMoon Rewards
//!
//! Holds a USDC (any SEP-41 / Stellar Asset Contract token) balance per
//! GitMoon repository. Anyone can fund a repo; only its maintainer (checked
//! in `registry`) can pay a contributor, and every payout must reference a
//! release that exists in `releases`. Three contracts, two hops:
//!
//! ```text
//! rewards.pay ──► registry.assert_maintainer   (auth + permission)
//!             ──► releases.is_published        (payout tied to a shipped release)
//!             ──► token.transfer               (USDC SAC)
//! ```

use soroban_sdk::{
    ContractExecutable,
    contract, contractclient, contracterror, contractevent, contractimpl, contracttype,
    panic_with_error, token, Address, BytesN, Env, String,
};

const DAY_IN_LEDGERS: u32 = 17_280;
const BUMP_AMOUNT: u32 = 30 * DAY_IN_LEDGERS;
const BUMP_THRESHOLD: u32 = BUMP_AMOUNT - DAY_IN_LEDGERS;

#[contractclient(name = "RegistryClient")]
pub trait RegistryInterface {
    fn assert_maintainer(env: Env, repo: String, caller: Address);
    fn is_registered(env: Env, repo: String) -> bool;
}

#[contractclient(name = "ReleasesClient")]
pub trait ReleasesInterface {
    fn is_published(env: Env, repo: String, version: String) -> bool;
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum RewardsError {
    InvalidAmount = 1,
    RepoNotRegistered = 2,
    InsufficientBalance = 3,
    ReleaseNotPublished = 4,
    Reentrancy = 5,
    SelfPayment = 6,
}

#[contracttype]
#[derive(Clone)]
enum DataKey {
    Admin,
    Registry,
    Releases,
    Token,
    Lock,
    Balance(String), // repo -> i128
    Paid(String),    // repo -> total paid i128
    Earned(Address), // contributor -> total earned i128
}

#[contractevent(topics = ["repo_funded"], data_format = "map")]
pub struct RepoFunded {
    #[topic]
    pub repo: String,
    pub from: Address,
    pub amount: i128,
    pub balance: i128,
}

#[contractevent(topics = ["contributor_paid"], data_format = "map")]
pub struct ContributorPaid {
    #[topic]
    pub repo: String,
    #[topic]
    pub contributor: Address,
    pub maintainer: Address,
    pub version: String,
    pub amount: i128,
    pub balance: i128,
}

#[contract]
pub struct Rewards;

#[contractimpl]
impl Rewards {
    /// Wired by Caatinga from `caatinga.artifacts.json`:
    /// `registry` / `releases` = sibling contract IDs, `token` = USDC SAC.
    pub fn __constructor(
        env: Env,
        admin: Address,
        registry: Address,
        releases: Address,
        token: Address,
    ) {
        let s = env.storage().instance();
        s.set(&DataKey::Admin, &admin);
        s.set(&DataKey::Registry, &registry);
        s.set(&DataKey::Releases, &releases);
        s.set(&DataKey::Token, &token);
    }

    /// Move `amount` of the reward token from `from` into the repo's pool.
    pub fn fund(env: Env, from: Address, repo: String, amount: i128) -> i128 {
        from.require_auth();
        if amount <= 0 {
            panic_with_error!(&env, RewardsError::InvalidAmount);
        }
        if !registry(&env).is_registered(&repo) {
            panic_with_error!(&env, RewardsError::RepoNotRegistered);
        }
        enter(&env);
        // Pull tokens first, then credit: if the transfer fails nothing is credited.
        token(&env).transfer(&from, &env.current_contract_address(), &amount);
        let balance = get_i128(&env, &DataKey::Balance(repo.clone())) + amount;
        set_i128(&env, &DataKey::Balance(repo.clone()), balance);
        leave(&env);
        RepoFunded {
            repo,
            from,
            amount,
            balance,
        }
        .publish(&env);
        balance
    }

    /// Maintainer pays `contributor` from the repo pool for work shipped in `version`.
    pub fn pay(
        env: Env,
        maintainer: Address,
        repo: String,
        contributor: Address,
        amount: i128,
        version: String,
    ) -> i128 {
        if amount <= 0 {
            panic_with_error!(&env, RewardsError::InvalidAmount);
        }
        if contributor == env.current_contract_address() {
            panic_with_error!(&env, RewardsError::SelfPayment);
        }
        // 1. The maintainer signs this exact payout, and the registry confirms the
        //    permission inside the same auth tree: rewards.pay -> registry.assert_maintainer.
        maintainer.require_auth();
        registry(&env).assert_maintainer(&repo, &maintainer);
        // 2. releases: payouts only for releases that were actually published.
        if !releases(&env).is_published(&repo, &version) {
            panic_with_error!(&env, RewardsError::ReleaseNotPublished);
        }
        enter(&env);
        // 3. Checks-effects-interactions: debit storage BEFORE the external transfer.
        let bkey = DataKey::Balance(repo.clone());
        let balance = get_i128(&env, &bkey);
        if balance < amount {
            panic_with_error!(&env, RewardsError::InsufficientBalance);
        }
        let new_balance = balance - amount;
        set_i128(&env, &bkey, new_balance);
        let pkey = DataKey::Paid(repo.clone());
        set_i128(&env, &pkey, get_i128(&env, &pkey) + amount);
        let ekey = DataKey::Earned(contributor.clone());
        set_i128(&env, &ekey, get_i128(&env, &ekey) + amount);

        token(&env).transfer(&env.current_contract_address(), &contributor, &amount);
        leave(&env);

        ContributorPaid {
            repo,
            contributor,
            maintainer,
            version,
            amount,
            balance: new_balance,
        }
        .publish(&env);
        new_balance
    }

    // ---------- public reads ----------

    pub fn balance(env: Env, repo: String) -> i128 {
        get_i128(&env, &DataKey::Balance(repo))
    }

    pub fn total_paid(env: Env, repo: String) -> i128 {
        get_i128(&env, &DataKey::Paid(repo))
    }

    pub fn earned(env: Env, contributor: Address) -> i128 {
        get_i128(&env, &DataKey::Earned(contributor))
    }

    pub fn token(env: Env) -> Address {
        env.storage().instance().get(&DataKey::Token).unwrap()
    }

    pub fn registry(env: Env) -> Address {
        env.storage().instance().get(&DataKey::Registry).unwrap()
    }

    pub fn releases(env: Env) -> Address {
        env.storage().instance().get(&DataKey::Releases).unwrap()
    }

    pub fn upgrade(env: Env, new_wasm_hash: BytesN<32>) {
        let admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        admin.require_auth();
        env.deployer().update_current_contract(ContractExecutable::Wasm(new_wasm_hash));
    }
}

fn registry(env: &Env) -> RegistryClient<'_> {
    let a: Address = env.storage().instance().get(&DataKey::Registry).unwrap();
    RegistryClient::new(env, &a)
}

fn releases(env: &Env) -> ReleasesClient<'_> {
    let a: Address = env.storage().instance().get(&DataKey::Releases).unwrap();
    ReleasesClient::new(env, &a)
}

fn token(env: &Env) -> token::Client<'_> {
    let a: Address = env.storage().instance().get(&DataKey::Token).unwrap();
    token::Client::new(env, &a)
}

/// Belt-and-braces reentrancy guard. Soroban already forbids a contract from
/// re-entering itself, but a guard keeps the invariant explicit and survives
/// future host changes.
fn enter(env: &Env) {
    if env.storage().instance().has(&DataKey::Lock) {
        panic_with_error!(env, RewardsError::Reentrancy);
    }
    env.storage().instance().set(&DataKey::Lock, &true);
}

fn leave(env: &Env) {
    env.storage().instance().remove(&DataKey::Lock);
    env.storage()
        .instance()
        .extend_ttl(BUMP_THRESHOLD, BUMP_AMOUNT);
}

fn get_i128(env: &Env, key: &DataKey) -> i128 {
    env.storage().persistent().get(key).unwrap_or(0)
}

fn set_i128(env: &Env, key: &DataKey, value: i128) {
    env.storage().persistent().set(key, &value);
    env.storage()
        .persistent()
        .extend_ttl(key, BUMP_THRESHOLD, BUMP_AMOUNT);
}

#[cfg(test)]
mod test;
