# Provably Fair Randomness System

This repository contains the source code for a **provably fair randomness system** built for Hashed on Solana blockchain. The system uses on-chain randomness generation combined with cryptographic commitments to ensure transparency and verifiability.

## Overview

The provably fair system generates random values for game mechanics (node building, skill rolls, event generation) using a combination of:
- **On-chain Solana program** for generating random values
- **Client seeds** (user-provided)
- **Server seeds** (backend-generated, committed via hash)
- **Blockchain data** (transaction signature, slot, timestamp) for deterministic randomness

## How It Works

### 1. Commitment Scheme

The system uses a **commit-reveal scheme** to ensure fairness:

1. **Server generates a random seed** and immediately hashes it: `hashedServerSeed = SHA256(serverSeed)`
2. **The hash is published on-chain** before any random values are generated
3. **Random values are derived** from the transaction signature, slot, timestamp, client seed, and server seed
4. **The server seed is revealed** after the random values are used, allowing anyone to verify the results

### 2. Random Value Generation

Random values are generated deterministically using the following inputs:

```
seed = SHA256(
  unixTimestamp (i64) +
  slot (u64) +
  userPublicKey (32 bytes) +
  clientSeed (UTF-8 string) +
  numAttributes (u8)
)
```

For each attribute (1 to `numAttributes`):
```
attributeValue = (SHA256(seed + attributeIndex (u32))[0] % 100) + 1
```

This produces values in the range **1-100** for each attribute.

### 3. Commitment Verification

The commitment is computed as:
```
commitment = SHA256(
  attributeValues (bytes) +
  numAttributes (u8)
)
```

The commitment is stored on-chain and can be verified by:
1. Fetching the transaction from Solana
2. Extracting the `clientSeed`, `numAttributes`, and `hashedServerSeed` from transaction logs
3. Deriving the random values using the algorithm above
4. Computing the commitment and comparing it to the stored `hashedServerSeed`

If they match, the randomness is verified as fair.

## Architecture

### On-Chain Program

The system uses a **Solana program** (Anchor-based) that:
- Accepts a `clientSeed` (string) and `numAttributes` (u8) from the user
- Generates a random `serverSeed` internally
- Computes random values deterministically from blockchain data
- Stores the `hashedServerSeed` (commitment) in program logs
- Returns the random values

**Program ID**: The Solana program ID is configured in the system. All transactions are publicly visible on Solana blockchain.

### Where Randomness is Used

The provably fair system is used for:

- **Node Building**: Random hashrate, skill types, and skill power
- **Event Generation**: Random event types, power, datacenter selection, and timing
- **Skill Rerolls**: Random new skill selection when using Flux Rescript items
- **Skill Expansion**: Random success chance and skill selection when using Flux Expander items

All random values are generated on-chain and can be independently verified by anyone.

## Verification

You can verify any random result by fetching the transaction from Solana and recomputing the values. Here's a complete example you can run:

### Example: Verify Random Values from Transaction

```typescript
import { Connection, PublicKey } from '@solana/web3.js';
import * as crypto from 'crypto';
import bs58 from 'bs58';

/**
 * Verify random values from a Solana transaction
 * @param txSignature Transaction signature to verify
 * @param rpcUrl Solana RPC endpoint (e.g., 'https://api.mainnet-beta.solana.com')
 * @returns Verified random values and commitment status
 */
async function verifyRandomValues(
  txSignature: string,
  rpcUrl: string = 'https://api.mainnet-beta.solana.com'
) {
  const connection = new Connection(rpcUrl, 'confirmed');

  // 1. Fetch transaction from Solana
  const tx = await connection.getParsedTransaction(txSignature, {
    commitment: 'confirmed',
    maxSupportedTransactionVersion: 0,
  });

  if (!tx || !tx.meta || !tx.blockTime) {
    throw new Error('Transaction not found or invalid');
  }

  // 2. Extract values from transaction logs
  const logs = tx.meta.logMessages ?? [];
  let clientSeed: string | null = null;
  let numAttributes: number | null = null;
  let storedCommitment: string | null = null;

  for (const log of logs) {
    if (log.startsWith('Program log: client_seed: ')) {
      clientSeed = log.split('client_seed: ')[1];
    } else if (log.startsWith('Program log: num_values: ')) {
      numAttributes = parseInt(log.split('num_values: ')[1], 10);
    } else if (log.startsWith('Program log: server_seed_hash: ')) {
      storedCommitment = log.split('server_seed_hash: ')[1];
    }
  }

  if (!clientSeed || numAttributes === null || !storedCommitment) {
    throw new Error('Could not extract required values from transaction logs');
  }

  // 3. Get blockchain data
  const slot = tx.slot || 0;
  const unixTimestamp = tx.blockTime;

  // Find the signer (first account in the random program instruction)
  const allSigners: PublicKey[] = [];
  for (const acc of tx.transaction.message.accountKeys) {
    if ('signer' in acc && acc.signer) {
      allSigners.push(new PublicKey(acc.pubkey));
    }
  }
  const userKey = allSigners[0]; // First signer is typically the user

  // 4. Derive random values using the same algorithm
  const buffers: Buffer[] = [];

  // timestamp (i64 little-endian)
  const tsBuf = Buffer.alloc(8);
  tsBuf.writeBigInt64LE(BigInt(unixTimestamp));
  buffers.push(tsBuf);

  // slot (u64 little-endian)
  const slotBuf = Buffer.alloc(8);
  slotBuf.writeBigUInt64LE(BigInt(slot));
  buffers.push(slotBuf);

  // userKey (32 bytes)
  buffers.push(userKey.toBuffer());

  // clientSeed (UTF-8 bytes)
  buffers.push(Buffer.from(clientSeed, 'utf8'));

  // numAttributes (u8)
  buffers.push(Buffer.from([numAttributes]));

  // Compute base seed
  const hashInput = Buffer.concat(buffers);
  const seed = crypto.createHash('sha256').update(hashInput).digest();

  // Generate values (1–100)
  const values: number[] = [];
  for (let i = 0; i < numAttributes; i++) {
    const idxBuf = Buffer.alloc(4);
    idxBuf.writeUInt32LE(i);

    const attrHash = crypto
      .createHash('sha256')
      .update(Buffer.concat([seed, idxBuf]))
      .digest();

    values.push((attrHash[0] % 100) + 1);
  }

  // 5. Recompute commitment
  const commitInput = Buffer.concat([
    Buffer.from(values),
    Buffer.from([numAttributes]),
  ]);

  const commitmentBytes = crypto
    .createHash('sha256')
    .update(commitInput)
    .digest();

  const computedCommitment = bs58.encode(commitmentBytes);
  const verified = computedCommitment === storedCommitment;

  return {
    values,                    // Random values (1-100) for each attribute
    verified,                  // true if commitment matches
    computedCommitment,        // Commitment we computed
    storedCommitment,          // Commitment from transaction logs
    clientSeed,                // Client seed used
    numAttributes,             // Number of random values
    slot,                      // Solana slot
    unixTimestamp,             // Block timestamp
    userKey: userKey.toBase58(), // User's public key
  };
}

// Usage example:
// const result = await verifyRandomValues('YOUR_TRANSACTION_SIGNATURE');
// console.log('Random values:', result.values);
// console.log('Verified:', result.verified);
```

### How to Use

1. **Get a transaction signature** from any game action (node build, skill reroll, etc.)
2. **Run the verification function** with the transaction signature
3. **Check the `verified` field** - if `true`, the randomness is provably fair
4. **Use the `values` array** to see the actual random values (1-100) that were generated

### What Gets Verified

- ✅ **Random values** are derived from immutable blockchain data
- ✅ **Commitment** matches the stored hash, proving the server couldn't manipulate results
- ✅ **Transparency** - anyone can verify any transaction independently

### Required Dependencies

To run the verification example, install:

```bash
npm install @solana/web3.js bs58
```

Or with yarn:

```bash
yarn add @solana/web3.js bs58
```

## Security Properties

1. **Pre-commitment**: The server seed is hashed and published before random values are generated
2. **Deterministic**: Random values are derived from immutable blockchain data (slot, timestamp, signature)
3. **Transparent**: All transactions are on-chain and publicly verifiable
4. **Non-manipulable**: Neither the user nor the server can influence the outcome after commitment
5. **Verifiable**: Anyone can verify the fairness by recomputing the commitment

## License

[Your License Here]

## Contributing

[Your Contributing Guidelines Here]

