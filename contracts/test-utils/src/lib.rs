#![warn(missing_docs)]

//! Shared test helpers for the MergeFi contracts (#1029).
//!
//! The escrow, milestones and maintenance-pool test modules used to each
//! carry their own copy of the same token/actor/event/auth helpers. They
//! live here instead so a change to the test harness is made once.
//!
//! This crate is only ever a `[dev-dependencies]` entry: it enables
//! `soroban-sdk/testutils` and links `std`, so it must never be pulled into
//! a contract's Wasm build.

use soroban_sdk::{
    testutils::{Address as _, Events as _},
    token, Address, Bytes, BytesN, Env, Event,
};

/// The privileged addresses every MergeFi contract is initialized with.
#[derive(Clone, Debug)]
pub struct Actors {
    /// Contract admin.
    pub admin: Address,
    /// Backend oracle authorized for routine payouts.
    pub oracle: Address,
    /// Protocol fee recipient.
    pub treasury: Address,
}

impl Actors {
    /// Generates a fresh, distinct admin/oracle/treasury triple.
    pub fn generate(env: &Env) -> Self {
        Self {
            admin: Address::generate(env),
            oracle: Address::generate(env),
            treasury: Address::generate(env),
        }
    }
}

/// Registers a Stellar Asset Contract administered by `admin` and returns
/// its address with admin (mint) and standard token clients.
pub fn create_token<'a>(
    env: &Env,
    admin: &Address,
) -> (Address, token::StellarAssetClient<'a>, token::Client<'a>) {
    let sac = env.register_stellar_asset_contract_v2(admin.clone());
    let address = sac.address();
    (
        address.clone(),
        token::StellarAssetClient::new(env, &address),
        token::Client::new(env, &address),
    )
}

/// Asserts `event` was published by `contract_id` in the current invocation.
pub fn assert_event<T: Event>(env: &Env, contract_id: &Address, event: T) {
    assert!(env
        .events()
        .all()
        .events()
        .contains(&event.to_xdr(env, contract_id)));
}

/// Runs `f` and asserts it panics with the host's `Auth/InvalidAction` error.
/// The typed `try_*` client methods collapse host errors into
/// `InvokeError::Abort`, so catching the panic is the only way to assert the
/// specific authorization error code.
pub fn assert_host_auth_error(f: impl FnOnce()) {
    let err = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f))
        .expect_err("expected the call to fail authorization");
    let message = if let Some(s) = err.downcast_ref::<&str>() {
        *s
    } else if let Some(s) = err.downcast_ref::<std::string::String>() {
        s.as_str()
    } else {
        panic!("authorization panic payload was not a string");
    };
    assert!(
        message.contains("Error(Auth, InvalidAction)"),
        "expected host auth error, got: {message}"
    );
}

/// Hash of the empty Wasm the test host installs as the executable for every
/// natively-registered contract (sha256 of zero bytes). Upgrading to it keeps
/// the native implementation dispatchable, so post-upgrade behaviour can be
/// asserted without shipping a compiled `.wasm` fixture.
pub fn native_wasm_hash(env: &Env) -> BytesN<32> {
    env.crypto().sha256(&Bytes::new(env)).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_wasm_hash_is_sha256_of_empty_input() {
        let env = Env::default();
        let expected: [u8; 32] = [
            0xe3, 0xb0, 0xc4, 0x42, 0x98, 0xfc, 0x1c, 0x14, 0x9a, 0xfb, 0xf4, 0xc8, 0x99, 0x6f,
            0xb9, 0x24, 0x27, 0xae, 0x41, 0xe4, 0x64, 0x9b, 0x93, 0x4c, 0xa4, 0x95, 0x99, 0x1b,
            0x78, 0x52, 0xb8, 0x55,
        ];
        assert_eq!(native_wasm_hash(&env), BytesN::from_array(&env, &expected));
    }

    #[test]
    fn actors_are_distinct() {
        let env = Env::default();
        let a = Actors::generate(&env);
        assert_ne!(a.admin, a.oracle);
        assert_ne!(a.admin, a.treasury);
        assert_ne!(a.oracle, a.treasury);
    }

    #[test]
    fn create_token_mints_to_holder() {
        let env = Env::default();
        env.mock_all_auths();
        let admin = Address::generate(&env);
        let holder = Address::generate(&env);
        let (_, asset, token) = create_token(&env, &admin);
        asset.mint(&holder, &42);
        assert_eq!(token.balance(&holder), 42);
    }
}
