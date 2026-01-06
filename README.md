# Provably Fair Randomness System

This repository contains the source code for a **provably fair randomness system** built on Solana blockchain fo Hashed Project. The system uses on-chain randomness generation combined with cryptographic commitments to ensure transparency and verifiability.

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

**Program ID**: Set via `RANDOM_PROGRAM_ID` environment variable

### Usage Examples

#### Node Building

When a user builds a node:
1. User provides a `clientSeed` (UUID)
2. Backend calls the randomness program with `numAttributes = 4`
3. Program generates 4 random values (1-100) for:
   - Hashrate range
   - Skill type (if applicable)
   - Skill power (if applicable)
   - Additional attributes
4. Values are mapped to node properties (hashrate, skills, etc.)
5. The `hashedServerSeed` is stored for later verification

#### Event Generation

For datacenter events:
1. Backend calls the randomness program with `numAttributes = 6`
2. Values are mapped to:
   - Event type (boost, blackout, breach, siphon)
   - Event power (0.0-1.0)
   - Datacenter selection (0-3)
   - Event duration (30-75 minutes)
   - Next event timing (20-35 minutes)
   - Second datacenter (for breach events)

#### Skill Rerolls (Flux Rescript)

When using a Flux Rescript item:
1. User provides a `clientSeed`
2. Backend includes the randomness instruction in the same transaction
3. Program generates random values for the new skill
4. The commitment is stored in the transaction logs

## Verification

### Manual Verification

To verify a random result:

1. **Get the transaction signature** from the game logs or database
2. **Fetch the transaction** from Solana:
   ```typescript
   const tx = await connection.getParsedTransaction(txSignature, {
     commitment: 'confirmed',
     maxSupportedTransactionVersion: 0,
   });
   ```
3. **Extract values from logs**:
   - `clientSeed`: From log `"Program log: client_seed: ..."`
   - `numAttributes`: From log `"Program log: num_values: ..."`
   - `hashedServerSeed`: From log `"Program log: server_seed_hash: ..."`
4. **Derive random values** using the algorithm in `deriveValues` function
5. **Verify commitment** matches the stored `hashedServerSeed`

### Automated Verification

The backend provides a verification endpoint that:
- Takes a transaction signature
- Fetches the transaction from Solana
- Derives the random values
- Verifies the commitment
- Returns the values and verification status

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

