#![no_std]
//! GitMoon Releases
//!
//! A maintainer publishes the SHA-256 of each release artifact (tarball, APK,
//! binary) under a version string. Anyone can then verify a downloaded file
//! against the on-chain hash. Permission is not stored here: every publish
//! calls `registry.assert_maintainer(repo, caller)`.

use soroban_sdk::{
    ContractExecutable,
    contract, contractclient, contracterror, contractevent, contractimpl, contracttype,
    panic_with_error, Address, BytesN, Env, String, Vec,
};

const DAY_IN_LEDGERS: u32 = 17_280;
const BUMP_AMOUNT: u32 = 30 * DAY_IN_LEDGERS;
const BUMP_THRESHOLD: u32 = BUMP_AMOUNT - DAY_IN_LEDGERS;
pub const MAX_VERSION_LEN: u32 = 64;
pub const MAX_RELEASES_PER_REPO: u32 = 500;

/// Interface of the GitMoon registry this contract depends on.
#[contractclient(name = "RegistryClient")]
pub trait RegistryInterface {
    fn assert_maintainer(env: Env, repo: String, caller: Address);
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum ReleasesError {
    VersionExists = 1,
    NotFound = 2,
    InvalidVersion = 3,
    TooManyReleases = 4,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Release {
    pub version: String,
    pub hash: BytesN<32>,
    pub publisher: Address,
    pub ledger: u32,
    pub timestamp: u64,
}

#[contracttype]
#[derive(Clone)]
enum DataKey {
    Admin,
    Registry,
    Release(String, String), // (repo, version)
    Versions(String),        // repo -> Vec<version>
}

#[contractevent(topics = ["release_published"], data_format = "map")]
pub struct ReleasePublished {
    #[topic]
    pub repo: String,
    pub version: String,
    pub hash: BytesN<32>,
    pub publisher: Address,
}

#[contract]
pub struct Releases;

#[contractimpl]
impl Releases {
    /// Wired by Caatinga: `registry` comes from `${contracts.registry.contractId}`.
    pub fn __constructor(env: Env, admin: Address, registry: Address) {
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::Registry, &registry);
    }

    /// Publish an immutable release. Versions cannot be overwritten.
    pub fn publish(env: Env, caller: Address, repo: String, version: String, hash: BytesN<32>) {
        let vlen = version.len();
        if vlen == 0 || vlen > MAX_VERSION_LEN {
            panic_with_error!(&env, ReleasesError::InvalidVersion);
        }
        // The maintainer signs this exact call (repo, version, hash)...
        caller.require_auth();
        // ...and the registry re-checks permission inside the same auth tree:
        // releases.publish -> registry.assert_maintainer.
        registry(&env).assert_maintainer(&repo, &caller);

        let key = DataKey::Release(repo.clone(), version.clone());
        if env.storage().persistent().has(&key) {
            panic_with_error!(&env, ReleasesError::VersionExists);
        }
        let vkey = DataKey::Versions(repo.clone());
        let mut versions: Vec<String> = env
            .storage()
            .persistent()
            .get(&vkey)
            .unwrap_or(Vec::new(&env));
        if versions.len() >= MAX_RELEASES_PER_REPO {
            panic_with_error!(&env, ReleasesError::TooManyReleases);
        }
        versions.push_back(version.clone());

        let release = Release {
            version: version.clone(),
            hash: hash.clone(),
            publisher: caller.clone(),
            ledger: env.ledger().sequence(),
            timestamp: env.ledger().timestamp(),
        };
        env.storage().persistent().set(&key, &release);
        env.storage().persistent().set(&vkey, &versions);
        bump(&env, &key);
        bump(&env, &vkey);
        env.storage()
            .instance()
            .extend_ttl(BUMP_THRESHOLD, BUMP_AMOUNT);

        ReleasePublished {
            repo,
            version,
            hash,
            publisher: caller,
        }
        .publish(&env);
    }

    // ---------- public reads ----------

    pub fn get_release(env: Env, repo: String, version: String) -> Option<Release> {
        env.storage()
            .persistent()
            .get(&DataKey::Release(repo, version))
    }

    /// True when `hash` matches the published hash for `repo@version`.
    pub fn verify(env: Env, repo: String, version: String, hash: BytesN<32>) -> bool {
        match env
            .storage()
            .persistent()
            .get::<_, Release>(&DataKey::Release(repo, version))
        {
            Some(r) => r.hash == hash,
            None => false,
        }
    }

    pub fn is_published(env: Env, repo: String, version: String) -> bool {
        env.storage()
            .persistent()
            .has(&DataKey::Release(repo, version))
    }

    pub fn versions(env: Env, repo: String) -> Vec<String> {
        env.storage()
            .persistent()
            .get(&DataKey::Versions(repo))
            .unwrap_or(Vec::new(&env))
    }

    pub fn latest(env: Env, repo: String) -> Option<Release> {
        let versions: Vec<String> = env
            .storage()
            .persistent()
            .get(&DataKey::Versions(repo.clone()))
            .unwrap_or(Vec::new(&env));
        match versions.last() {
            Some(v) => env.storage().persistent().get(&DataKey::Release(repo, v)),
            None => None,
        }
    }

    pub fn registry(env: Env) -> Address {
        env.storage().instance().get(&DataKey::Registry).unwrap()
    }

    pub fn upgrade(env: Env, new_wasm_hash: BytesN<32>) {
        let admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        admin.require_auth();
        env.deployer().update_current_contract(ContractExecutable::Wasm(new_wasm_hash));
    }
}

fn registry(env: &Env) -> RegistryClient<'_> {
    let addr: Address = env.storage().instance().get(&DataKey::Registry).unwrap();
    RegistryClient::new(env, &addr)
}

fn bump(env: &Env, key: &DataKey) {
    env.storage()
        .persistent()
        .extend_ttl(key, BUMP_THRESHOLD, BUMP_AMOUNT);
}

#[cfg(test)]
mod test;
