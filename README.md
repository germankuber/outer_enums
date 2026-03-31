# Outer Enums in FRAME

This repository demonstrates the **Outer Enum** pattern used in Substrate/FRAME development. It provides a simplified, standalone example of how pallets define their own types (Call, Event, Error) and how these are aggregated into unified runtime types.

## What are Outer Enums?

Outer Enums are **aggregate types** that unify separate types from individual pallets into a single unified type used by the Runtime. This abstraction pattern is fundamental throughout FRAME development.

In a Substrate runtime, each pallet defines its own:
- **Call** - Dispatchable extrinsics
- **Event** - Events emitted by the pallet
- **Error** - Error types returned by the pallet

The runtime then aggregates all of these into unified types:
- `RuntimeCall`
- `RuntimeEvent`
- `DispatchError`

## The Four Main Outer Enums

| Enum | Pallet Level | Runtime Level |
|------|--------------|---------------|
| Call | `balances::Call`, `staking::Call` | `RuntimeCall` |
| Event | `balances::Event`, `democracy::Event` | `RuntimeEvent` |
| Error | `balances::Error`, `staking::Error` | `DispatchError` |
| Origin | `pallet::Origin` | `RuntimeOrigin` |

## SCALE Encoding Pattern

When pallet types are wrapped in their runtime counterparts, the encoding **prepends a pallet index byte**. This is crucial for transaction decoding and event parsing.

### Example Output

```
Pallet Call:   [0, 7, 7, 7, ...]        // Just the call data
Runtime Call:  [1, 0, 7, 7, 7, ...]     // Pallet index (1) + call data
Pallet Error:  [2]                      // Error variant index
Runtime Error: [1, 2, 2]                // Module(1) + pallet(2) + error(2)
Pallet Event:  [0, 1, 0, 2, 0, ...]     // Event data
Runtime Event: [0, 0, 1, 0, 2, 0, ...]  // Pallet index (0) + event data
```

## Code Structure

```
src/main.rs
├── balances module     → Call, Error, Event
├── democracy module    → Call, Error, Event
├── staking module      → Call, Error, Event + Into<DispatchError>
├── runtime_primitives  → ModuleError, DispatchError
└── runtime module      → PalletIndex, RuntimeCall, RuntimeEvent
```

## Key Concepts Demonstrated

### 1. Pallet-Level Types

Each pallet defines its own enums:

```rust
mod balances {
    #[derive(Encode)]
    pub enum Call {
        transfer { to: AccountId, amount: Balance },
        transfer_all { to: AccountId },
    }
}
```

### 2. Runtime Aggregation

The runtime wraps all pallet types:

```rust
#[derive(Encode)]
pub enum RuntimeCall {
    BalancesCall(balances::Call),
    DemocracyCall(democracy::Call),
    StakingCall(staking::Call),
}
```

### 3. Error Conversion

Pallet errors convert to runtime errors with pallet index:

```rust
impl Into<DispatchError> for staking::Error {
    fn into(self) -> DispatchError {
        DispatchError::Module(ModuleError {
            pallet: PalletIndex::Staking as u8,  // 2
            error: self as u8,
        })
    }
}
```

### 4. Event Conversion (Into/TryFrom)

Events can be converted bidirectionally:

```rust
impl Into<RuntimeEvent> for balances::Event {
    fn into(self) -> RuntimeEvent {
        RuntimeEvent::BalancesEvent(self)
    }
}

impl TryFrom<RuntimeEvent> for balances::Event {
    // Extract pallet event from runtime event
}
```

## Running

```bash
cargo run
```

## References

- [Polkadot Blockchain Academy - Outer Enum Slides](https://polkadot-blockchain-academy.github.io/pba-content/hong-kong-2024/syllabus/6-FRAME/5-FRAME_Extras/Outer_Enum_Slides.html)
- [PBA Lecture Video - Outer Enums](https://www.youtube.com/watch?v=OCBC1pMYPoc)
- [parity-scale-codec](https://docs.rs/parity-scale-codec)

## License

MIT
