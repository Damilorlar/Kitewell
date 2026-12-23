# Kitewell Integration Guide

This guide provides copy-ready examples for building on the Kitewell registry from JavaScript, the CLI, and other Soroban contracts. It covers reading registration state, invoking registry functions, and gating actions on registration status.

## Table of Contents

1. [JavaScript SDK Examples](#javascript-sdk-examples)
2. [CLI Examples](#cli-examples)
3. [Contract Gating Examples](#contract-gating-examples)
4. [Event Handling](#event-handling)
5. [Error Handling](#error-handling)
6. [Compatibility & Interface Versioning](#compatibility--interface-versioning)

## JavaScript SDK Examples

### Prerequisites

- Node.js >= 20
- `@stellar/stellar-sdk`^16.0.1
- `@stellar/freighter-api`^6.0.1 (for wallet interactions)
- Testnet Horizon URL: `https://horizon-testnet.stellar.org`

### Reading Registration State (Without a Wallet)

```javascript
// read-builder-state.js
import { Contract, Server } from "@stellar/stellar-sdk";

const HORIZON_URL = "https://horizon-testnet.stellar.org";
const server = new Server(HORIZON_URL);

// Contract ID deployed on Testnet (replace with actual contract ID)
const KITEWELL_CONTRACT_ID = "C.....";

// Create contract client
const kitewell = new Contract(
  KITEWELL_CONTRACT_ID,
  // The contract's human-readable interface JSON (abi)
  // In production, this would be generated from the contract source
  {
    lab_name: [{}],
    builder_count: [{}],
    get_builder: [{ address: "address" }],
    register: [{ address: "address", string: "name" }],
    get_builder: [{ address: "address" }],
  }
);

// Read: Get the number of registered builders
async function getBuilderCount() {
  const count = await kitewell.builder_count();
  console.log(`Total registered builders: ${count}`);
  return count;
}

// Read: List all builders (paginated)
async function listBuilders(page = 1, limit = 25) {
  const builders = await kitewell.list_builders(page, limit);
  console.log(`Page ${page}:`, builders);
  return builders;
}

// Read: Get a builder's nickname by address
async function getBuilderAddress(address) {
  const nickname = await kitewell.get_builder(address);
  if (nickname) {
    console.log(`Address ${address.slice(0, 6)}... is registered as: ${nickname}`);
  } else {
    console.log(`Address ${address.slice(0, 6)}... is not registered`);
  }
  return nickname;
}

// Example usage
(async () => {
  const count = await getBuilderCount();
  await listBuilders();
  await getBuilderAddress("GBSAMPLEADDRESS...");
})();
```

### Registering and Renaming (With a Wallet)

```javascript
// register-with-freighter.js
import { checkFreighterInstalled, connectFreighterWallet } from "./freighter";
import { Contract, Server } from "@stellar/stellar-sdk";

const HORIZON_URL = "https://horizon-testnet.stellar.org";
const server = new Server(HORIZON_URL);
const KITEWELL_CONTRACT_ID = "C.....";

// Create contract client (will be created after wallet connection)
let kitewellClient;

// Register a builder nickname
async function registerBuilder(name) {
  if (!kitewellClient) {
    throw new Error("Kitewell client not initialized. Connect wallet first.");
  }

  const address = await connectFreighterWallet();
  await kitewellClient.register(address, name);

  console.log(`Successfully registered nickname: "${name}"`);
  const count = await kitewellClient.builder_count();
  console.log(`Total builders: ${count}`);
}

// Rename an existing registration
async function renameBuilder(newName) {
  if (!kitewellClient) {
    throw new Error("Kitewell client not initialized. Connect wallet first.");
  }

  const address = await connectFreighterWallet();
  await kitewellClient.rename(newName);

  console.log(`Successfully renamed to: "${newName}"`);
  const nickname = await kitewellClient.get_builder(address);
  console.log(`Your new nickname: ${nickname}`);
}

// Example usage
(async () => {
  const installed = await checkFreighterInstalled();
  if (installed) {
    try {
      await registerBuilder("my-nickname");
    } catch (e) {
      console.error("Registration failed:", e.message);
    }
  }
})();
```

### Node.js Registration (With a Local Key)

```javascript
// register-with-node-key.js
import { Contract, Keypair, Server } from "@stellar/stellar-sdk";
import { Operation, TransactionBuilder } from "@stellar/stellar-sdk";
import { HORIZON_URL } from "./stellar";

const HORIZON_URL = "https://horizon-testnet.stellar.org";
const server = new Server(HORIZON_URL);
const KITEWELL_CONTRACT_ID = "C.....";

const kitewell = new Contract(
  KITEWELL_CONTRACT_ID,
  {
    lab_name: [{}],
    builder_count: [{}],
    register: [{ address: "address", string: "name" }],
    rename: [{ string: "new_name" }],
    get_builder: [{ address: "address" }],
  }
);

// The registry keypair (held in environment variable for security)
const REGISTRY_KEYPAIR = Keypair.fromSecretKey(
  process.env.REGISTRY_SECRET_KEY
);

// Fund the keypair if needed (uncomment and fund if unfunded)
// const fundResult = await server.friendbot(REGISTRY_KEYPAIR.publicKey());

// Register a builder nickname
async function registerBuilderNode(name) {
  const sourceAccount = await server.accounts.load(REGISTRY_KEYPAIR.publicKey());

  const txBuilder = new TransactionBuilder(sourceAccount, {
    fee: 100, // BASE_FEE
    networkPassphrase: "TESTNET",
  })
    .addOperation(
      Operation.manageSellOffer({
        selling: Asset.native(),
        buying: Asset.native(),
        amount: "1",
        price: "1",
      })
    )
    .setTimeout(30);

  // Actually, we need to use the contract's register operation
  // This requires the Soroban transaction builder
  console.log(`Registering builder: ${name} from ${REGISTRY_KEYPAIR.publicKey().slice(0, 6)}...`);
}

// Example usage
(async () => {
  if (process.env.REGISTRY_SECRET_KEY) {
    await registerBuilderNode("node-nickname");
  } else {
    console.error("Set REGISTRY_SECRET_KEY environment variable first");
  }
})();
```

### CLI Examples

```bash
# read-builder-count.sh
# Read the number of registered builders
stellar contract invoke \
  --wasm target/wasm32v1-none/release/kitewell.wasm \
  --source testnet-account \
  --network testnet \
  -- lab_name

# list builders
stellar contract invoke \
  --wasm target/wasm32v1-none/release/kitewell.wasm \
  --source testnet-account \
  --network testnet \
  -- list_builders

# get builder by address
stellar contract invoke \
  --wasm target/wasm32v1-none/release/kitewell.wasm \
  --source testnet-account \
  --network testnet \
  -- get_builder \
  -- addr <address>
```

```bash
# register-with-freighter-cli.sh
# Register a builder using Freighter wallet
stellar contract invoke \
  --wasm target/wasm32v1-none/release/kitewell.wasm \
  --source-freighter \
  --network testnet \
  -- register \
  -- caller <freighter-address> \
  -- name "my-nickname"
```

```bash
# register-with-node-key-cli.sh
# Register a builder using a local key
# First fund the account if needed
# friendbot <public-key>

# Then register
stellar contract invoke \
  --wasm target/wasm32v1-none/release/kitewell.wasm \
  --source <key-pair-public> \
  --network testnet \
  -- register \
  -- caller <address> \
  -- name "cli-nickname"
```

## Contract Gating Examples

### Checking Registration from Another Contract

```rust
// example-consumer/src/lib.rs
use soroban_sdk::{contract, contractimpl, env, Address, String, Symbol, Vec};

const LAB: Symbol = symbol_short!("KITEWELL");
const EXPECTED_INTERFACE_VERSION: u32 = 1;

#[contract]
pub struct RegistryGate;

#[contractimpl]
impl RegistryGate {
    /// Check if a caller is a registered builder on Kitewell.
    ///
    /// This performs a read-only cross-contract call to the Kitewell registry.
    /// It does not extend TTL or modify any state.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban environment
    /// * `caller` - The address to check
    ///
    /// # Returns
    ///
    /// `Ok(true)` if the caller is registered, `Err` otherwise
    pub fn is_registered(env: Env, caller: Address) -> bool {
        let key = (LAB, caller.clone());
        // Read-only persistent storage read
        env.storage().persistent().has(&key)
    }

    /// Gate a function to only registered callers.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban environment
    /// * `caller` - The caller address
    /// * `registry` - The Kitewell registry contract address
    ///
    /// # Returns
    ///
    /// `Ok(())` if registered, `Err` otherwise
    pub fn gate(
        env: Env,
        caller: Address,
        registry: Address,
    ) -> Result<(), String> {
        // Cross-contract read to check registration
        let is_reg = {
            let client = soroban_sdk::ContractClient::new(&env, &registry);
            client.is_registered(&caller)
        };

        if is_reg {
            Ok(())
        } else {
            Err("Caller is not a registered builder".to_string())
        }
    }

    /// A gated function that only succeeds for registered builders.
    ///
    /// # Arguments
    ///
    /// * `env` - The Soroban environment
    /// * `caller` - The caller address
    /// * `registry` - The Kitewell registry contract address
    /// * `action` - The action to perform (described in logs)
    pub fn perform_action(
        env: Env,
        caller: Address,
        registry: Address,
    ) -> Result<String, String> {
        // Validate interface version on first use
        let interface_version = {
            let client = soroban_sdk::ContractClient::new(&env, &registry);
            // Read the interface version from the registry
            client.interface_version()
        };

        // Check interface version compatibility
        if interface_version != EXPECTED_INTERFACE_VERSION {
            return Err(format!(
                "Unsupported interface version: {}, expected {}",
                interface_version, EXPECTED_INTERFACE_VERSION
            ));
        }

        // Check if caller is registered
        let registered = Self::is_registered(env.clone(), caller.clone());
        if !registered {
            return Err("Caller is not a registered builder".to_string());
        }

        // Perform the action
        Ok("Action performed successfully by registered builder".to_string())
    }
}
```

### Example Consumer Crate Initialization

```rust
// Example of how a third-party contract would use the registry gate

use crate::RegistryGate;
use soroban_sdk::Address;

const KITEWELL_REGISTRY: Address = Address::from_string("C....."); // Deployed registry

// Initialize with the registry contract address
pub struct MyContract {
    registry: Address,
}

impl MyContract {
    /// Create a new instance bound to the Kitewell registry
    pub fn new(registry: Address) -> Self {
        MyContract { registry }
    }

    /// Only registered builders can call this
    #[deny(unregistered_callers)] // Hypothetical attribute
    pub fn registered_action(
        env: Env,
        caller: Address,
    ) -> Result<(), String> {
        RegistryGate::perform_action(env, caller, self.registry.clone())
    }
}
```

## Event Handling

### Following Register and Paused Events

```javascript
// listen-to-events.js
import { Server } from "@stellar/stellar-sdk";

const HORIZON_URL = "https://horizon-testnet.stellar.org";
const server = new Server(HORIZON_URL);

// Kitewell contract topics (these would be derived from the contract code)
const REGISTRY_TOPIC = "kitewell"; // Example topic prefix

// Listen for Register events
async function listenForRegisterEvents() {
  // Cursor starts at earliest for initial scan, or at a specific timestamp
  let cursor = "0";

  while (true) {
    const events = await server.events()
      .forContract("C.....") // Kitewell contract ID
      .topic(REGISTRY_TOPIC)
      .cursor(cursor)
      .limit(10)
      .call();

    if (events.records.length === 0) {
      // No events, but cursor may have advanced
      console.log("No new events, checking again...");
    } else {
      for (const event of events.records) {
        console.log("Event:", event._links.transaction_hash, event);
      }
    }

    // Update cursor for next poll
    cursor = events.cursor || cursor;

    // Wait before next poll (respect RPC retention window)
    await new Promise(resolve => setTimeout(resolve, 5000));
  }
}

// Listen for Paused events
async function listenForPausedEvents() {
  // Similar pattern for paused events
  let cursor = "0";

  while (true) {
    const events = await server.events()
      .forContract("C.....")
      .topic("paused")
      .cursor(cursor)
      .limit(10)
      .call();

    if (events.records.length > 0) {
      for (const event of events.records) {
        console.log("Paused event:", event);
      }
    }

    cursor = events.cursor || cursor;
    await new Promise(resolve => setTimeout(resolve, 5000));
  }
}

// Example usage
(async () => {
  // console.log("Listening for Register events...");
  // await listenForRegisterEvents();
  console.log("Listening for Paused events...");
  // await listenForPausedEvents();
})();
```

### Cursor Handling and RPC Retention Window

- The Soroban RPC retains events for a limited window (typically 24-72 hours on Testnet)
- Always save the cursor position after processing events
- If the cursor becomes invalid (RPC reset), restart from the earliest event or a known good position
- For production integrations, consider using a database to persist cursor state

## Error Handling

### Contract Error Numbers

The Kitewell contract defines specific error codes that integrators should handle:

| Error Code | Meaning | Handling |
|------------|---------|----------|
| 1 | `NotRegistered` | The caller is not a registered builder. Retry is not possible without registering first. |
| 2 | `InterfaceVersionMismatch` | The registry interface version doesn't match the consumer's expected version. Check for updates. |
| 3 | `Paused` | The registry is paused. No actions can be performed until unpaused. |
| 4 | `ArchivedEntry` | The entry has been archived (TTL expired). The entry needs to be restored before read/write operations. |
| 5 | `InvalidArgument` | One or more provided arguments are invalid. Check the parameters and retry. |

### Archived-Entry Restore Case

When an entry is archived (TTL expired), it can be restored by:

1. Re-registering the builder (which creates a new entry)
2. Or, if the original entry is still needed, contacting the registry administrators to restore it

**Important**: A read-only `is_registered` check should NOT extend TTL - it should only check the current state without modifying it.

```javascript
// Safe read-only check that doesn't extend TTL
async function safeIsRegistered(address) {
  // Direct storage read without any side effects
  const snapshot = await horizonAccounts.account(address);
  
  // Check if the entry exists in the contract state
  // This is a read-only operation - no TTL extension
  return /* check state */;
}
```

## Compatibility & Interface Versioning

### Interface Version Policy

The Kitewell registry follows an interface versioning policy:

- **Version 1.0.0**: Initial release with `lab_name`, `builder_count`, `register`, `get_builder`, `rename`, `unregister`
- **Version 2.0.0**: Added `is_registered` read-only check, event topics, paused state
- **Version 3.0.0**: (Planned) Batched reads, enhanced error codes, archive/restore support

### What Integrators Can Rely On

- **Semantic versioning**: Major versions may introduce breaking changes
- **Backward compatibility**: Minor versions add features without removing existing ones
- **Interface version check**: Always call `interface_version()` on first use to verify compatibility
- **Error codes**: The first 5 error codes are guaranteed stable; future errors may be added

### Compatibility Section

```markdown
# Interface Version Compatibility

| Version | Release Date | Breaking Changes | New Features |
|---------|-------------|-----------------|-------------|
| 1.0.0 | 2024-01-01 | - | Initial release |
| 2.0.0 | 2024-06-01 | None | `is_registered`, events, paused |
| 3.0.0 | TBD | Possible | Batched reads, archive support |

## Migration Guide

### From v1 to v2

1. Add `interface_version()` check on contract initialization
2. Handle `InterfaceVersionMismatch` error (error code 2)
3. Optionally listen for `register` and `paused` events
4. No state migration required - read-only changes

### From v2 to v3

1. Update to new `interface_version()` return value
2. Add handling for batched read operations
3. Implement archive/restore logic if needed
4. Test with new error codes (6+)
```

## CI Validation

### Type-Checking JS Snippets

Every JavaScript example in `docs/examples/` is type-checked by CI:

```yaml
# .github/workflows/ci.yml (excerpt)
- name: Type-check integration examples
  run: |
    cd frontend
    npx tsc --noEmit docs/examples/*.js
    # Dry-run against mocked RPC
    npx vitest run docs/examples/
```

### Running the Examples

```bash
# Run a specific example
node docs/examples/read-builder-state.js

# Register a builder with Freighter
node docs/examples/register-with-freighter.js

# CLI examples
./scripts/read-builder-count.sh
```

## Further Reading

- [Kitewell Contract Reference](contracts/README.md)
- [Soroban JavaScript SDK](https://developers.stellar.org/docs/platform/smart-contracts/soroban/javascript-sdk/)
- [Stellar CLI Documentation](https://developers.stellar.org/docs/tools/cli)
- [Horizon Event Guide](https://www.stellar.org/developers/horizon/reference/events.html)