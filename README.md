# ⚰️ Archived — memory-crystal

> **This repo is archived.** It was an early experiment that was never fully developed.

## Why Archived

Early crystallized memory experiment. Superseded by penrose-memory with aperiodic tiling and tile lifecycle.

## Where to Go Now

👉 **[SuperInstance/penrose-memory](https://github.com/SuperInstance/penrose-memory)** — the production version.

## Can I Use This Code?

If there's code here, fork it. Run with it. The ideas were real — the implementations just didn't land.

## Fleet Context

Part of the [Cocapn fleet](https://github.com/SuperInstance). The fleet now uses tile lifecycle, Lamport clocks, and simulation-first coordination.

Archived: 2026-05-13

## What it does

A small file-backed store for short notes. Each note becomes a JSON tile with a
summary (long text is cut to about 512 bytes), extracted numbers, capitalised
words and quotes, and a score between 0 and 1. Old, low-scored notes can be
forgotten. Search is by exact word, not by meaning.

```rust,no_run
use memory_crystal::{Crystal, SalienceMap};

let mut crystal = Crystal::open(std::path::Path::new("notes"))?;
crystal.crystallize("Alice fixed the pool bug on 3 March.", SalienceMap::default())?;
let found = crystal.recall_collective("pool bug", 5)?;
assert!(!found.is_empty());
# Ok::<(), memory_crystal::CrystalError>(())
```

## Licence

MIT

## Installation

```toml
[dependencies]
memory-crystal = "0.2"
```

## Example

See [`examples/basic.rs`](examples/basic.rs) for the smallest working use:

```sh
cargo run --example basic
```

## Limitations

This is a 0.x research-grade crate: the API may change between minor versions, and it has not been independently audited. Where results are numerical, they are computed in floating point with tolerances, so validate against your own references before relying on them in production.

## Links

- API docs: https://docs.rs/memory-crystal
- crates.io: https://crates.io/crates/memory-crystal
