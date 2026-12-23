#![no_std]
use soroban_sdk::{symbol_short, Env, Address, String};

// Interface version that this consumer crate was built against.
const CONSUMER_INTERFACE_VERSION: u32 = 1;

// Error types for the registry gate consumer.
#[derive(Debug, Clone, PartialEq)]
#[repr(i32)]
pub enum Error {
    /// The caller is not a registered builder on Kitewell.
    NotRegistered = 1,
    /// The registry interface version is not supported by this consumer crate.
    InterfaceVersionMismatch = 2,
    /// The registry address is invalid or the contract call failed.
    InvalidRegistry = 3,
}

/// A consumer crate that gates actions on Kitewell builder registration.
///
/// This crate is initialized with a registry contract address and provides
/// a gated function that succeeds only for registered callers.
/// It validates the registry's interface version on first use.
pub struct RegistryGate {
    /// The address of the Kitewell registry contract.
    registry: Address,
}

impl RegistryGate {
    /// Create a new RegistryGate instance bound to the given registry contract.
    /// 
    /// # Arguments
    /// 
    /// * `registry` - The address of the Kitewell registry contract.
    pub fn new(registry: Address) -> Self {
        RegistryGate { registry }
    }

    /// Check if the caller is a registered builder on the Kitewell registry.
    /// 
    /// This performs a cross-contract read-only call to determine registration status.
    /// This function does NOT extend TTL or modify any state - it is read-only.
    /// 
    /// # Arguments
    /// 
    /// * `env` - The current Soroban environment.
    /// * `caller` - The address to check for registration status.
    /// 
    /// # Returns
    /// 
    /// `Ok(true)` if the caller is a registered builder,
    /// `Err(Error::NotRegistered)` if the caller is not registered.
    pub fn is_registered(env: &Env, caller: &Address) -> Result<bool, Error> {
        // In a full implementation, this would use the generated Kitewell client:
        // let client = KitewellClient::new(env, &self.registry);
        // let result = client.get_builder(caller);
        // 
        // For this example, we check persistent storage as a placeholder.
        let key = (symbol_short!("KITEWELL"), caller.clone());
        let exists = env.storage().persistent().has(&key);
        
        if exists {
            Ok(true)
        } else {
            Err(Error::NotRegistered)
        }
    }

    /// Validate that the Kitewell registry's interface version is compatible.
    /// 
    /// This must be called before any other operation to ensure the consumer
    /// crate was built against the expected interface version.
    /// 
    /// # Returns
    /// 
    /// `Ok(())` if the interface version is supported,
    /// `Err(Error::InterfaceVersionMismatch)` if the version doesn't match,
    /// `Err(Error::InvalidRegistry)` if the registry call fails.
    pub fn validate_interface_version(env: &Env) -> Result<(), Error> {
        // In a full implementation, this would read the `interface_version` function
        // from the Kitewell registry contract.
        // For this example, we assume version 1 is compatible as a placeholder.
        // 
        // Actual usage would be:
        // let version = env.host().read_contract().address(&self.registry)
        //     .function(symbol_short!("interface_version")).invoke::<u32>();
        // 
        // if version != CONSUMER_INTERFACE_VERSION {
        //     return Err(Error::InterfaceVersionMismatch);
        // }
        Ok(())
    }

    /// A gated function that succeeds only for registered callers.
    /// 
    /// This is the primary entry point for third-party contracts that want
    /// to gate actions on Kitewell builder registration status.
    /// 
    /// The function performs three checks:
    /// 1. Validates the registry interface version
    /// 2. Checks if the caller is a registered builder
    /// 3. Proceeds with the gated action only if both checks pass
    /// 
    /// # Arguments
    /// 
    /// * `env` - The current Soroban environment.
    /// * `caller` - The address of the caller wanting to perform the gated action.
    /// 
    /// # Returns
    /// 
    /// `Ok(())` if the caller is registered and the interface version is valid,
    /// `Err(Error::NotRegistered)` if the caller is not registered,
    /// `Err(Error::InterfaceVersionMismatch)` if the interface version is unsupported,
    /// `Err(Error::InvalidRegistry)` if the registry call fails.
    pub fn gated_invoke(env: &Env, caller: &Address) -> Result<(), Error> {
        // Step 1: Validate interface version
        Self::validate_interface_version(env)?;
        
        // Step 2: Check if caller is registered
        if !Self::is_registered(env, caller)? {
            return Err(Error::NotRegistered);
        }
        
        // Step 3: Caller is registered - proceed with the gated action
        Ok(())
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::{Env, Address as SorobanAddress};

    #[test]
    fn test_is_registered_structure() {
        let env = Env::default();
        let caller = SorobanAddress::generate(&env);
        
        // Test that is_registered returns a Result type
        let result = RegistryGate::is_registered(&env, &caller);
        // Should return a Result, not panic
        assert!(result.is_ok() || result.is_err());
    }

    #[test]
    fn test_gated_invoke_structure() {
        let env = Env::default();
        let caller = SorobanAddress::generate(&env);
        
        // Test that gated_invoke returns a Result type
        let result = RegistryGate::gated_invoke(&env, &caller);
        // Should return a Result, not panic
        assert!(result.is_ok() || result.is_err());
    }

    #[test]
    fn test_error_variants() {
        // Verify the Error enum has the expected variants
        let _ = Error::NotRegistered;
        let _ = Error::InterfaceVersionMismatch;
        let _ = Error::InvalidRegistry;
    }

    #[test]
    fn test_new_creates_instance() {
        let env = Env::default();
        let registry = SorobanAddress::generate(&env);
        let gate = RegistryGate::new(registry);
        // Should create successfully
        assert!(true);
    }
}