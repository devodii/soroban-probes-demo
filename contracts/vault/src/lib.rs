#![no_std]
use soroban_sdk::{contract, contractimpl, contracterror, contracttype, panic_with_error, Address, Env};

#[contracttype]
enum Key {
    Admin,
    Balance(Address),
}

#[contracterror]
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum Error {
    NotPositive = 1,
    NotEnough = 2,
    AlreadyInitialised = 3,
}

#[contract]
pub struct Vault;

#[contractimpl]
impl Vault {
    pub fn initialize(env: Env, admin: Address) {
        admin.require_auth();
        if env.storage().instance().has(&Key::Admin) {
            panic_with_error!(&env, Error::AlreadyInitialised);
        }
        env.storage().instance().set(&Key::Admin, &admin);
    }

    pub fn deposit(env: Env, user: Address, amount: i128) {
        user.require_auth();
        if amount <= 0 {
            panic_with_error!(&env, Error::NotPositive);
        }
        let key = Key::Balance(user);
        let balance: i128 = env.storage().persistent().get(&key).unwrap_or(0);
        env.storage().persistent().set(&key, &(balance + amount));
    }

    pub fn quick_deposit(env: Env, user: Address, amount: i128) {
        let key = Key::Balance(user);
        let balance: i128 = env.storage().persistent().get(&key).unwrap_or(0);
        env.storage().persistent().set(&key, &(balance + amount));
    }

    pub fn withdraw(env: Env, user: Address, amount: i128) {
        user.require_auth();
        let key = Key::Balance(user);
        let balance: i128 = env.storage().persistent().get(&key).unwrap_or(0);
        if amount <= 0 || balance < amount {
            panic_with_error!(&env, Error::NotEnough);
        }
        env.storage().persistent().set(&key, &(balance - amount));
    }

    pub fn balance(env: Env, user: Address) -> i128 {
        env.storage().persistent().get(&Key::Balance(user)).unwrap_or(0)
    }
}
