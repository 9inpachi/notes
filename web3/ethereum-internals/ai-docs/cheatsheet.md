# Ethereum Internals Cheatsheet

One-page recap of every concept in these docs. Values are mainnet in the Fusaka era (mid-2026).
Each section links to the full doc. Terms are defined in the [Glossary](glossary.md).

---

## Key numbers

| Thing | Value |
|---|---|
| Slot | 12 s, at most one block |
| Epoch | 32 slots = 6.4 min |
| Time to finality | about 2 epochs (about 13 min) |
| Supermajority for justification | ⅔ of staked ETH |
| Min stake to activate a validator | 32 ETH |
| Max effective balance | 32 ETH (`0x01`), 2048 ETH (`0x02`) |
| Sync committee | 512 validators, rotates every 256 epochs (about 27 h) |
| Committees per slot (target) | 64 |
| Plain ETH transfer | 21,000 gas |
| Per-transaction gas cap (EIP-7825) | about 16.78M gas |
| Blob size | about 128 KB, deleted after about 18 days |
| Blobs per block | target 14, max 21 (after BPO2) |
| "Far future" epoch | `18446744073709551615` (2⁶⁴−1) means "not scheduled" |
| Units | 1 ETH = 10⁹ gwei = 10¹⁸ wei |

---

## The node: two programs ([Overview](00-overview.md))

| | Execution layer (EL) | Consensus layer (CL) |
|---|---|---|
| Question it answers | "What happens when this tx runs?" | "Which blocks count, in what order, and when are they final?" |
| Holds | EVM, world state, mempool | Beacon state, validator registry, fork choice, finality |
| Public API | JSON-RPC (`eth_*`), port 8545 | Beacon API (`/eth/v1/...`), port 5052 |
| Clients | Geth, Nethermind, Besu, Reth, Erigon | Lighthouse, Prysm, Teku, Nimbus, Lodestar |

A beacon block wraps the EL's **execution payload** (ordered transactions plus the resulting state root).

### The three APIs

| API | Who uses it | Port | Auth |
|---|---|---|---|
| JSON-RPC (`eth_*`) | apps, wallets | 8545 | none built in |
| Beacon API (`/eth/v1/...`) | you, validator clients | 5052 | **none**, keep it on localhost |
| Engine API (`engine_*`) | CL and EL only | 8551 | JWT shared secret |

---

## Execution layer

### Accounts and state ([EVM & State](01-execution-layer/01-evm-and-state.md))

- **EOA**: controlled by a private key, can start transactions. Since EIP-7702 it can point at code temporarily.
- **Contract account**: controlled by its code, runs only when called, has storage.
- Every account has four fields: `nonce`, `balance` (wei), `codeHash`, `storageRoot`.
- **State** is the current value and is overwritten. **Receipts** record what happened (status, gas used, logs) and never change.
- State is stored in a Merkle Patricia Trie. It hashes to one 32-byte **state root**, which allows small proofs (`eth_getProof`). Verkle trees are on the roadmap, not live.
- **Full node** keeps recent state. **Archive node** keeps every historical state (multiple TB; Erigon or Reth).

### Transactions and gas ([Transactions & Gas](01-execution-layer/02-transactions-and-gas.md))

Fields: `nonce`, `to`, `value`, `data`, `gasLimit`, fee fields, signature.

| Type | Name | Fee fields | Used by |
|---|---|---|---|
| `0x0` | Legacy | `gasPrice` | old tooling |
| `0x1` | Access list (EIP-2930) | `gasPrice` + access list | rare |
| `0x2` | EIP-1559 | `maxFeePerGas`, `maxPriorityFeePerGas` | the default |
| `0x3` | Blob (EIP-4844) | 1559 fields + `maxFeePerBlobGas`, blob hashes | rollups |
| `0x4` | Set code (EIP-7702) | 1559 fields + authorization | smart-account wallets |

**EIP-1559 fee**

- Price per gas paid = `min(maxFee, baseFee + tip)`.
- **Base fee** is set by the protocol and **burned**. It rises when the last block was over half full and falls when under.
- **Tip** (priority fee) goes to the proposer.
- Example: base 20 gwei, tip 2, max 30, 21,000 gas. Cost = 21,000 × 22 = 462,000 gwei. The 20 gwei part is burned.
- If a tx runs out of gas, it reverts and the gas is still paid.
- Blobs have their own separate base fee.

### Mempool, MEV, and block building ([Mempool & Block Building](01-execution-layer/03-mempool-and-block-building.md))

- **Mempool**: each node's pool of valid, pending transactions, shared by gossip. There is no single mempool, and **private mempools** send transactions straight to builders to avoid front-running.
- **MEV** (Maximal Extractable Value): profit from choosing and ordering transactions in a block. Main kinds:
  - **Arbitrage**: trade on a price gap between two exchanges.
  - **Liquidation**: be first to liquidate an under-collateralized loan for the bonus.
  - **Sandwich**: trade just before and just after a victim's large swap.
- **Supply chain**: searchers find opportunities and send bundles. Builders assemble full blocks. Relays run a sealed auction. The proposer picks the highest bid.
- **PBS** (proposer-builder separation): the proposer sells the right to build its block. Today this runs outside the protocol through **MEV-Boost**.
- **Commit, then reveal**: the relay shows only the header. The proposer signs the header first, then the relay reveals the body. Neither side can cheat.
- The CL does not care how a payload was built.
- **ePBS** (EIP-7732) would move PBS into the protocol and remove trust in relays. Planned for Glamsterdam, not live.

### JSON-RPC ([JSON-RPC API](01-execution-layer/05-json-rpc-api.md))

Request body: `{"jsonrpc":"2.0","method":"...","params":[...],"id":1}`

| Method | Returns |
|---|---|
| `eth_blockNumber` | current block height (hex) |
| `eth_getBalance(addr, tag)` | balance in wei (hex) |
| `eth_getTransactionCount(addr, tag)` | nonce |
| `eth_call(tx, tag)` | read-only call result, no gas, no signature |
| `eth_estimateGas(tx)` | estimated gas |
| `eth_sendRawTransaction(raw)` | tx hash |
| `eth_getTransactionReceipt(hash)` | `null` if pending; `status` `0x1` success, `0x0` revert; `logs` |
| `eth_getLogs(filter)` | historical events, used by indexers |
| `eth_getBlockByNumber(tag, full)` | a block |
| `eth_gasPrice`, `eth_feeHistory` | fee data |
| `eth_chainId` | chain id (1 = mainnet) |

- Block tags: `latest`, `safe`, `finalized`, `pending`, `earliest`, or a hex number. Use **`finalized`** for money decisions.
- Namespaces: `eth_*` (public), `net_*`, `web3_*`, `txpool_*`, `debug_*`/`trace_*` (client-specific, often disabled), `engine_*` (private, CL only).
- Hex rules: quantities have no leading zeros (`0x41`). Byte data keeps its full width.

---

## Consensus layer

### Proof of stake and Gasper ([PoS & Gasper](02-consensus-layer/01-pos-and-gasper.md))

- PoS: security comes from staked ETH that can be destroyed (slashed). It uses about 99.9% less energy than PoW.
- **Gasper** = LMD-GHOST + Casper FFG.

| | LMD-GHOST | Casper FFG |
|---|---|---|
| Question | Which block is the head right now? | Which blocks are permanent? |
| How | From the last finalized block, follow the child with the most attestation weight | ⅔ votes on checkpoints justify them, and a second justification finalizes |
| Speed | every slot, can change | every epoch or two, permanent |

### Slots, epochs, committees ([Beacon Chain](02-consensus-layer/02-beacon-chain-slots-epochs.md))

- One proposer per slot. A slot is empty if the proposer is offline.
- At epoch boundaries: committees are reshuffled, rewards are counted, finality is checked.
- **Committee**: a random group of validators that attests in one slot. Every active validator attests once per epoch.
- **RANDAO**: randomness that every proposer mixes in. It drives the shuffle.
- **Beacon state** holds: validator registry, balances, RANDAO, justified and finalized checkpoints, participation, latest execution payload header. Since Pectra it also holds `pending_deposits`, `pending_partial_withdrawals`, `pending_consolidations`.
- **SSZ** is the CL's encoding (the EL uses RLP).

**`state_id` values**: `head`, `finalized`, `justified`, `genesis`, a slot number, or a state root.

### Finality and fork choice ([Finality & Fork Choice](02-consensus-layer/06-finality-and-fork-choice.md))

| Stage | Meaning |
|---|---|
| Head | latest block chosen by fork choice, can still be reorged |
| Justified | a checkpoint that ⅔ of stake voted for |
| Finalized | a justified checkpoint that justified the next one; permanent |

- **Checkpoint**: the first block of an epoch.
- **Supermajority link**: ⅔ of stake votes source = X, target = Y, so X justifies Y.
- **Reorg**: the head switches to a different recent block. Only possible above the last finalized checkpoint.
- **Why ⅔**: two conflicting finalized checkpoints need at least ⅓ of stake to double-vote. That ⅓ gets slashed. This is "economic finality."
- **Finality stall**: under ⅔ online means blocks continue but nothing finalizes. The inactivity leak then starts.

### Validator lifecycle ([Validator Lifecycle](02-consensus-layer/03-validator-lifecycle.md))

Deposit → activation queue → active → exit queue → exited → withdrawable → swept.

- Deposit: at least 32 ETH to the deposit contract, with a BLS pubkey and withdrawal credentials. Since EIP-6110, the CL sees deposits in about an epoch, not about 12 h.
- Queues are rate-limited. Since Pectra the limit is total ETH per epoch, not validator count.
- Exits are voluntary (signed message), forced (slashed or balance too low), or triggered from the EL by the withdrawal address (EIP-7002).
- Withdrawals are automatic sweeps with no transaction. **Partial** withdrawal sweeps the balance above the cap while active. **Full** withdrawal sweeps everything after exit.

| Withdrawal credentials | Max effective balance | Rewards |
|---|---|---|
| `0x00` (legacy BLS) | none | must upgrade before withdrawing |
| `0x01` (regular) | 32 ETH | excess is swept to your address |
| `0x02` (compounding) | 2048 ETH | rewards stay staked and compound |

**`Validator` record fields**: `pubkey`, `withdrawal_credentials`, `effective_balance` (gwei), `slashed`, `activation_eligibility_epoch`, `activation_epoch`, `exit_epoch`, `withdrawable_epoch`.

- `balance` is the real balance. `effective_balance` is rounded down in 1 ETH steps, capped, and used for rewards and vote weight.

### Duties ([Duties](02-consensus-layer/04-duties.md))

| Duty | How often | What it does |
|---|---|---|
| Attest | once per epoch | votes **head** (for LMD-GHOST) plus **source** and **target** (for Casper FFG) |
| Propose | rare, chance grows with stake | builds and signs the slot's block, earns tips and MEV |
| Sync committee | rare | 512 validators sign the head for about 27 h so light clients can follow cheaply |

- **Aggregation**: BLS signatures over the same message merge into one, plus a bitlist of who signed. Aggregators publish them and the proposer includes them.
- An attestation also claims the execution payload is valid, so the EL must check it first.
- Since EIP-7917, the proposer schedule is fixed one epoch ahead.

### Rewards, penalties, slashing ([Rewards & Slashing](02-consensus-layer/05-rewards-penalties-slashing.md))

| | Trigger | Cost |
|---|---|---|
| Reward | correct, on-time duties | most income comes from attestations; proposals are rare but large |
| Penalty | offline, late, or wrong vote | about what you would have earned; **no slashing for downtime** |
| Slashing | double proposal, or a double or surround vote | immediate burn, forced exit, then a correlation penalty |

- **Correlation penalty**: grows with how many others were slashed around the same time. A lone mistake is modest; a mass event can take the whole stake.
- Pectra lowered the initial slashing penalty for `0x02` validators.
- Main real cause of slashing: the same keys running on two machines.
- **Inactivity leak**: if finality stalls for several epochs, offline validators lose stake faster and faster until online validators are ⅔ again. Then finality resumes and the leak stops.
- Yield per validator falls as total staked ETH rises.

---

## The Merge and the Engine API

### The Merge ([The Merge](03-el-cl-interface/01-the-merge.md))

- Sept 15, 2022. PoW replaced by PoS. The Beacon Chain had run in parallel since Dec 2020.
- Triggered by **Terminal Total Difficulty** (TTD), not a block number.
- Changed: consensus, energy (−99.9%), fixed 12 s slots, lower issuance.
- Did **not** change: fees, throughput, accounts, contracts, JSON-RPC.

### Engine API ([Engine API](03-el-cl-interface/02-engine-api.md))

| Method (current version) | Meaning | When |
|---|---|---|
| `engine_forkchoiceUpdatedV3` | set head, safe, finalized; with `payloadAttributes` it starts a build and returns `payloadId` | every slot and on head change |
| `engine_getPayloadV5` | return the built payload plus blobs bundle | when this node proposes |
| `engine_newPayloadV4` | execute and validate an incoming payload | each new block |
| `engine_exchangeCapabilities` | agree on supported method versions | on connect |
| `engine_getBlobsV2` | blob fetch for PeerDAS | Fusaka |

- Responses: `VALID`, `INVALID`, `SYNCING`, `ACCEPTED`. The last two allow **optimistic sync**: the CL follows the head before the EL has verified it.
- **JWT**: both clients read the same `jwt.hex` (32 random bytes). Each request carries a token whose `iat` must be within ±60 s.
- **Verifying a block**: `newPayload` → `VALID` → `forkchoiceUpdated` → attest.
- **Proposing**: `forkchoiceUpdated` + `payloadAttributes` → `payloadId` → `getPayload` → wrap, sign, broadcast.

---

## Clients ([EL clients](01-execution-layer/04-el-clients.md), [CL clients](02-consensus-layer/07-cl-clients.md))

| EL client | Language | Known for |
|---|---|---|
| Geth | Go | original, most common (diversity risk) |
| Nethermind | C# | performance, operator favorite |
| Besu | Java | enterprise |
| Reth | Rust | modern, modular, fast |
| Erigon | Go | compact storage, archive nodes |

| CL client | Team | Language | Known for |
|---|---|---|---|
| Lighthouse | Sigma Prime | Rust | speed, safety |
| Prysm | Offchain Labs | Go | historically largest |
| Teku | ConsenSys | Java | enterprise, BN and VC in one process |
| Nimbus | Status | Nim | very light hardware |
| Lodestar | ChainSafe | TypeScript | web tooling, light clients |

**Client diversity**: keep every client under 33% of the network. A buggy CL client above ⅓ can halt finality. Above ⅔ it can finalize a wrong chain, and its validators can be slashed together. Any EL pairs with any CL.

---

## Lighthouse

### Structure ([Architecture](04-lighthouse/01-architecture.md))

| | Beacon node (`lighthouse bn`) | Validator client (`lighthouse vc`) |
|---|---|---|
| Does | follows the chain, fork choice, Engine API, serves Beacon API | holds signing keys, signs duties, slashing protection |
| Keys | none | signing keys (EIP-2335 keystores) |
| Network | public p2p (discv5, gossipsub, req/resp) | talks only to a beacon node |

- Split for security (keys never face the internet), flexibility (one BN can serve many VCs), and safe upgrades.
- DB: hot plus freezer storage, old states rebuilt by replay, so old slots are slower to query. Use NVMe. Default path `~/.lighthouse/<network>/`.
- Other subcommands: `lighthouse account` (keys), `lighthouse db` (DB maintenance).

### Setup ([Installation & Setup](04-lighthouse/02-installation-and-setup.md))

```bash
openssl rand -hex 32 | tr -d "\n" > ~/.ethereum/jwt.hex

reth node --authrpc.addr 127.0.0.1 --authrpc.port 8551 --authrpc.jwtsecret ~/.ethereum/jwt.hex

lighthouse bn --network mainnet \
  --execution-endpoint http://localhost:8551 \
  --execution-jwt ~/.ethereum/jwt.hex \
  --checkpoint-sync-url https://mainnet.checkpoint.sigp.io \
  --http
```

- **Checkpoint sync** starts from a recent finalized state, so the node is usable in minutes. History is backfilled later.
- Other flags: `--http-address`, `--http-port`, `--datadir`, `--metrics`, `--disable-deposit-contract-sync`, `--builder` (MEV-Boost).
- The Beacon API has no authentication. Never expose it without a firewall, VPN, or auth proxy.

### Validator client ([Validator Client & CLI](04-lighthouse/05-validator-client-and-cli.md))

```bash
lighthouse account validator import --directory ./validator_keys --network mainnet
lighthouse account validator list --network mainnet
lighthouse vc --network mainnet --beacon-nodes http://localhost:5052 \
  --suggested-fee-recipient 0xYourAddress
```

- **Signing key** is hot and lives in the VC. **Withdrawal key** stays offline, so a hacked VC host cannot take the principal.
- Always set `--suggested-fee-recipient`, or proposal tips and MEV may be lost.
- MEV: `--builder` on the BN, `--builder-proposals` on the VC. Remote signer: `--web3-signer`.
- Never run the same keys in two places. To migrate, stop the old VC, then export and import slashing protection (EIP-3076):

```bash
lighthouse account validator slashing-protection export slashing.json --network mainnet
lighthouse account validator slashing-protection import slashing.json --network mainnet
```

- VC loop each epoch: fetch duties → check slashing-protection DB → sign → submit.

### Beacon API quick reference ([HTTP API](04-lighthouse/03-beacon-node-http-api.md), [Fetching Validator Info](04-lighthouse/04-fetching-validator-info.md))

Base URL: `export BN=http://localhost:5052`. Path shape: `/eth/{v1|v2}/{beacon|node|validator|config}/...`

| Goal | Request |
|---|---|
| One validator (index **or** pubkey) | `GET /eth/v1/beacon/states/{state_id}/validators/{id}` |
| Many validators, filter by status | `GET .../validators?id=1&id=2&status=active` (or `POST` with `{"ids":[],"statuses":[]}`) |
| Balances only | `GET .../validator_balances?id=...` |
| Finality | `GET .../finality_checkpoints` |
| Committees | `GET .../committees?epoch={e}` |
| Head header | `GET /eth/v1/beacon/headers/head` |
| Sync status | `GET /eth/v1/node/syncing` |
| Health | `GET /eth/v1/node/health` → 200 ready, 206 syncing, 503 not ready |
| Version, identity, peers | `GET /eth/v1/node/version`, `/identity`, `/peer_count` |
| Proposer duties | `GET /eth/v1/validator/duties/proposer/{epoch}` |
| Attester duties | `POST /eth/v1/validator/duties/attester/{epoch}` body `["1234"]` |
| Sync duties | `POST /eth/v1/validator/duties/sync/{epoch}` body `["1234"]` |

```bash
curl -s "$BN/eth/v1/beacon/states/head/validators/1234" | jq '.data.status'
```

**Status values**: `pending_initialized`, `pending_queued`, `active_ongoing`, `active_exiting`, `active_slashed`, `exited_unslashed`, `exited_slashed`, `withdrawal_possible`, `withdrawal_done`. Check the prefix for a quick answer.

**Response rules**

- The payload is always under `.data`. Some responses add `execution_optimistic` and `finalized` flags.
- 64-bit numbers come back as JSON **strings**. In JS use `BigInt`, not `Number`.
- Balances are in gwei.
- Trust answers only when `is_syncing`, `is_optimistic`, and `el_offline` are all `false`.
- Healthy chain: finalized epoch is about 2 behind the current epoch (head slot ÷ 32).
- `Accept: application/octet-stream` returns SSZ instead of JSON.
- `/lighthouse/*` endpoints are Lighthouse-only. Use `/eth/*` for portable code.

---

## Network upgrades ([Network Upgrades](05-network-upgrades.md))

Names combine the EL city and the CL star, for example Pectra = Prague + Electra.

| Upgrade | Date | Main changes |
|---|---|---|
| Beacon Chain genesis | Dec 2020 | PoS chain starts in parallel |
| The Merge (Paris + Bellatrix) | Sep 2022 | PoW → PoS |
| Shapella (Shanghai + Capella) | Apr 2023 | staking withdrawals |
| Dencun (Cancun + Deneb) | Mar 2024 | blobs (EIP-4844), cheap L2 data |
| Pectra (Prague + Electra) | May 2025 | MaxEB 2048 (7251), EL-triggered exits (7002), fast deposits (6110), EOA set code (7702) |
| Fusaka (Fulu + Osaka) | Dec 3, 2025 | PeerDAS (7594), BPO forks (7892), proposer lookahead (7917), tx gas cap (7825), secp256r1 precompile (7951) |
| BPO1, BPO2 | Dec 9, 2025, Jan 7, 2026 | blob target and max raised to 14 and 21 |
| Glamsterdam | expected Q3 2026, not live | ePBS (7732), block-level access lists (7928). 6 s slots (7782) were dropped. |

- **PeerDAS**: nodes sample small random pieces of blob data instead of downloading every blob.
- **BPO fork**: a small fork that only changes blob limits.

---

## Common mix-ups

- `balance` (real) vs `effective_balance` (rounded, capped, used for math).
- `head` / `latest` (can reorg) vs `finalized` (permanent).
- Engine API (private, JWT, 8551) vs JSON-RPC (8545) vs Beacon API (5052).
- Penalty (offline, small) vs slashing (double-signing, severe).
- Signing key (hot, in the VC) vs withdrawal key (cold, offline).
- Beacon node (reads the chain, no keys) vs validator client (signs).
- State (current, overwritten) vs receipts and logs (history, append-only).
- An epoch field of 2⁶⁴−1 means "not scheduled", not an error.
