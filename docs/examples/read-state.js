// Example: Read builder count from Kitewell registry
// This script reads the number of registered builders without needing a wallet

import { Contract } from "@stellar/stellar-sdk";

const HORIZON_URL = "https://horizon-testnet.stellar.org";
const server = new (await import("@stellar/stellar-sdk")).Server(HORIZON_URL);

// Contract ID on Testnet - replace with actual deployed contract
const KITEWELL_CONTRACT_ID = "C.....";

// Contract client interface (minimal ABI)
const kitewell = new Contract(
  KITEWELL_CONTRACT_ID,
  {
    lab_name: [],
    builder_count: [],
    get_builder: [{ address: "address" }],
  }
);

// Read the number of registered builders
async function main() {
  try {
    const count = await kitewell.builder_count();
    console.log(`📊 Total registered builders: ${count}`);
    
    // Example: Get a specific builder's nickname
    const testAddress = "GBSAMPLEADDRESS..."; // Replace with real address
    const nickname = await kitewell.get_builder(testAddress);
    
    if (nickname) {
      console.log(`👤 ${testAddress.slice(0, 6)}... is registered as: ${nickname}`);
    } else {
      console.log(`ℹ️ ${testAddress.slice(0, 6)}... is not registered`);
    }
  } catch (error) {
    console.error("❌ Error reading builder state:", error.message);
    process.exit(1);
  }
}

main();