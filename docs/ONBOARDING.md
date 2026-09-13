# Corrovia onboarding

Welcome. This guide gets you from a fresh clone to a working mental model of the codebase.

Corrovia is an **experimental** Rust engine for attribute-aware full-text search over structured documents. Expect APIs, index format, and internals to change.

## What we are building

Documents are indexed ahead of time; queries run against a separate read-oriented index. The goal is to combine **attribute filtering** with **full-text search** while keeping index construction and query execution apart.

Intended flow:

```text
structured documents  →  index builder  →  index database  →  search service
```

Today only the core library (`corrovia-core`) exists. The query service and stable index format are still early / incomplete.

## Prerequisites

| Tool | Why |
|------|-----|
| [Rust](https://rustup.rs/) with **edition 2024** support (Rust **1.85+**) | Build the crate |
| [protobuf compiler](https://grpc.io/docs/protoc-installation/) (`protoc`) | `build.rs` compiles `proto/*.proto` via `tonic-build` |
| Git | Clone and contribute |

Optional but useful: `rust-analyzer`, `cargo-fmt`, `clippy`.

Install Rust:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup update
```

Confirm:

```bash
rustc --version   # >= 1.85
cargo --version
protoc --version
```

## Clone and build

```bash
git clone <repo-url> Corrovia
cd Corrovia/corrovia-core
cargo build
cargo test
```

The Cargo package is still named `rustdex` (historical); the product name is **Corrovia**. Treat `corrovia-core` as the main crate going forward.

## Repository layout

```text
Corrovia/
├── README.md                 # Project overview
├── LICENSE                   # MIT
├── docs/
│   └── ONBOARDING.md         # This file
└── corrovia-core/            # Core library crate
    ├── Cargo.toml
    ├── build.rs              # Compiles protobuf definitions
    ├── proto/
    │   └── helloworld.proto  # Placeholder gRPC service (not production search API)
    └── src/
        ├── lib.rs            # Crate root; module wiring
        ├── domain.rs         # Document / field / ID types
        ├── builder/          # Index construction (forward, value encoding)
        ├── indices/          # Read-side index traits and impls
        ├── encoders/         # Value storage and lookup
        └── database/         # Scalar type vocabulary (early)
```

## Mental model

### Domain (`domain.rs`)

- `DocumentId` — dense document identity used inside indexes.
- `ValueIdx` — index into a sorted / encoded value dictionary (`NOT_FOUND` sentinel exists).
- `Scalar` / `Field` / `Document` — structured document shape (scalar or set fields keyed by name).

### Build path (`builder/`)

Builders accumulate inserts, then materialize compact indexes:

- **Value encoder builder** — deduplicates field values, assigns `RefIdx`, then builds a `ValueEncoder` plus a translation table to stable `ValueIdx` values (unused values can be dropped).
- **Forward index builder** — maps each `DocumentId` to a value reference; `build` rewrites refs through the translation table into a `ForwardIndexImpl`.

`Builder` is the higher-level upsert/delete trait over full `Document`s; concrete wiring is still evolving.

### Read path (`indices/`, `encoders/`)

- `ForwardIndex` — `DocumentId` → single `ValueIdx`.
- `MultiForwardIndex` — `DocumentId` → slice of `ValueIdx` (offset + values layout).
- `ValueStorage` / `ValueLookup` — decode or binary-search values in a `ValueEncoder`.

### RPC placeholder

`tonic` + `prost` and `proto/helloworld.proto` are scaffolding for a future search service. Do not treat the Greeter API as part of the search design.

## Suggested first reading order

1. Root [README.md](../README.md) — product intent and naming.
2. `src/domain.rs` — vocabulary.
3. `src/builder/encoder.rs` + `src/builder/forward.rs` — how indexes are built.
4. `src/indices/forward.rs` + `src/encoders/mod.rs` — how indexes are read.
5. `src/lib.rs` tests — tiny end-to-end smoke of forward lookup.

## Day-one checklist

- [ ] Toolchain and `protoc` installed
- [ ] `cargo build` and `cargo test` succeed in `corrovia-core`
- [ ] You can explain forward index vs value dictionary in one sentence each
- [ ] You know the package name is `rustdex` while the product is Corrovia

## Current status (honest snapshot)

| Area | Status |
|------|--------|
| Domain types | Present, still shaping |
| Forward index build/read | Working in-memory prototypes + unit tests |
| Inverted / full-text index | Stub / empty (`builder/inverted.rs`) |
| Database / persistence | Minimal type enum only |
| Query language & search service | Not implemented |
| Public API stability | None — experimental |

Open TODO in encoder code: split primitive vs string/bytes encoder builders.

## Working conventions

- Prefer small, focused changes with unit tests next to the code under test.
- Keep build-time and query-time concerns separate when adding features.
- Do not assume the protobuf Greeter service is the search API.
- License is MIT (see [LICENSE](../LICENSE)).

## Where to contribute next

High-leverage areas once you are oriented:

1. Finish value encoder variants (primitives vs `str` / bytes).
2. Implement inverted index builder and posting lists.
3. Persist indexes to a durable format and load them for read-only query.
4. Replace the helloworld proto with a real search RPC surface (or drop it until needed).
5. Rename the Cargo package from `rustdex` to something Corrovia-aligned when ready.

## Questions

If something in this guide disagrees with the code, trust the code and update this document.
