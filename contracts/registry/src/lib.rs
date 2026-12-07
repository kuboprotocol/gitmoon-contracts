#![no_std]
//! GitMoon Registry
//!
//! Source of truth for "who maintains which GitMoon repository".
//! Other GitMoon contracts (`releases`, `rewards`) never store maintainers
//! themselves: they call `assert_maintainer` here, so a maintainer transfer
//! is picked up by every dependent contract at once.

use soroban_sdk::{
    ContractExecutable,
    contract, contracterror, contractevent, contractimpl, contracttype, panic_with_error, Address,
    BytesN, Env, String,
};

/// Max length of a repository slug, e.g. `kuboprotocol/gitmoon`.
pub const MAX_SLUG_LEN: u32 = 100;

const DAY_IN_LEDGERS: u32 = 17_280;
const BUMP_AMOUNT: u32 = 30 * DAY_IN_LEDGERS;
const BUMP_THRESHOLD: u32 = BUMP_AMOUNT - DAY_IN_LEDGERS;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum RegistryError {
    AlreadyRegistered = 1,
    NotRegistered = 2,
    NotMaintainer = 3,
    InvalidSlug = 4,
    SameMaintainer = 5,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RepoInfo {
    pub maintainer: Address,
    pub registered_at: u32,
    pub updated_at: u32,
}

#[contracttype]
#[derive(Clone)]
enum DataKey {
    Admin,
    Repo(String),
    Count,
}

#[contractevent(topics = ["repo_registered"], data_format = "map")]
pub struct RepoRegistered {
    #[topic]
    pub repo: String,
    pub maintainer: Address,
}

#[contractevent(topics = ["maintainer_transferred"], data_format = "map")]
pub struct MaintainerTransferred {
    #[topic]
    pub repo: String,
    pub from: Address,
    pub to: Address,
}

#[contract]
pub struct Registry;

#[contractimpl]
impl Registry {
    /// `admin` may only upgrade the contract code. It has no power over repositories.
    pub fn __constructor(env: Env, admin: Address) {
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::Count, &0u32);
    }

    /// Register a GitMoon repository slug to `maintainer`. The maintainer signs.
    pub fn register(env: Env, repo: String, maintainer: Address) {
        maintainer.require_auth();
        check_slug(&env, &repo);
        let key = DataKey::Repo(repo.clone());
        if env.storage().persistent().has(&key) {
            panic_with_error!(&env, RegistryError::AlreadyRegistered);
        }
        let now = env.ledger().sequence();
        let info = RepoInfo {
            maintainer: maintainer.clone(),
            registered_at: now,
            updated_at: now,
        };
        env.storage().persistent().set(&key, &info);
        bump_persistent(&env, &key);
        let count: u32 = env.storage().instance().get(&DataKey::Count).unwrap_or(0);
        env.storage().instance().set(&DataKey::Count, &(count + 1));
        bump_instance(&env);
        RepoRegistered { repo, maintainer }.publish(&env);
    }

    /// Hand the repository to a new maintainer. Both the current and the new
    /// maintainer sign, so a repo can never be pushed onto a wrong address.
    pub fn transfer_maintainer(env: Env, repo: String, new_maintainer: Address) {
        let key = DataKey::Repo(repo.clone());
        let mut info = load(&env, &key);
        if info.maintainer == new_maintainer {
            panic_with_error!(&env, RegistryError::SameMaintainer);
        }
        info.maintainer.require_auth();
        new_maintainer.require_auth();
        let from = info.maintainer.clone();
        info.maintainer = new_maintainer.clone();
        info.updated_at = env.ledger().sequence();
        env.storage().persistent().set(&key, &info);
        bump_persistent(&env, &key);
        MaintainerTransferred {
            repo,
            from,
            to: new_maintainer,
        }
        .publish(&env);
    }

    /// Cross-contract permission check used by `releases` and `rewards`.
    ///
    /// Panics unless `caller` is the repo's maintainer AND `caller` authorized
    /// this invocation. Dependent contracts call `caller.require_auth()` first,
    /// so the signed authorization tree is `dependent.fn -> registry.assert_maintainer`;
    /// a signature for one repo or one call cannot be replayed for another.
    /// The function has no side effects, so a stand-alone signature for it
    /// grants nothing.
    pub fn assert_maintainer(env: Env, repo: String, caller: Address) {
        let info = load(&env, &DataKey::Repo(repo));
        if info.maintainer != caller {
            panic_with_error!(&env, RegistryError::NotMaintainer);
        }
        caller.require_auth();
    }

    // ---------- public reads ----------

    pub fn maintainer(env: Env, repo: String) -> Address {
        load(&env, &DataKey::Repo(repo)).maintainer
    }

    pub fn get_repo(env: Env, repo: String) -> Option<RepoInfo> {
        env.storage().persistent().get(&DataKey::Repo(repo))
    }

    pub fn is_registered(env: Env, repo: String) -> bool {
        env.storage().persistent().has(&DataKey::Repo(repo))
    }

    pub fn is_maintainer(env: Env, repo: String, who: Address) -> bool {
        match env
            .storage()
            .persistent()
            .get::<_, RepoInfo>(&DataKey::Repo(repo))
        {
            Some(info) => info.maintainer == who,
            None => false,
        }
    }

    pub fn repo_count(env: Env) -> u32 {
        env.storage().instance().get(&DataKey::Count).unwrap_or(0)
    }

    pub fn admin(env: Env) -> Address {
        env.storage().instance().get(&DataKey::Admin).unwrap()
    }

    /// In-place upgrade (used by `ctg upgrade`). Admin only.
    pub fn upgrade(env: Env, new_wasm_hash: BytesN<32>) {
        let admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        admin.require_auth();
        env.deployer().update_current_contract(ContractExecutable::Wasm(new_wasm_hash));
    }
}

fn load(env: &Env, key: &DataKey) -> RepoInfo {
    match env.storage().persistent().get::<_, RepoInfo>(key) {
        Some(info) => info,
        None => panic_with_error!(env, RegistryError::NotRegistered),
    }
}

fn check_slug(env: &Env, repo: &String) {
    let len = repo.len();
    if len == 0 || len > MAX_SLUG_LEN {
        panic_with_error!(env, RegistryError::InvalidSlug);
    }
}

fn bump_persistent(env: &Env, key: &DataKey) {
    env.storage()
        .persistent()
        .extend_ttl(key, BUMP_THRESHOLD, BUMP_AMOUNT);
}

fn bump_instance(env: &Env) {
    env.storage()
        .instance()
        .extend_ttl(BUMP_THRESHOLD, BUMP_AMOUNT);
}

#[cfg(test)]
mod test;
