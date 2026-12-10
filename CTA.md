# Claude Theft Auto engine

This is a fork of [larp-amd](https://github.com/iceboerg00/larp-amd) (itself a fork of Larp), under the same licence (GPL-3.0, see `LICENSE`).

- Branch `upstream-main` follows the source it was forked from: larp-amd `amd-4.6.1` (commit `6b5c936`, 2026-12-08).
- Branch `cta` holds our changes on top, one commit per change.

## What this fork changes

| Date | Change |
|---|---|
| 2026-12-10 | `larp warm`: makes the host pipelines earlier runs listed with no title running, printing `warm <made> / <of>` as it goes (`apps/larp/src/warm.rs`, `larp_gpu::pipeline::warm`). |
| 2026-12-10 | `larp warm --check`: prints `warm check <missing> / <of>`, how many of those pipelines have no blob on disk, without making any (`larp_gpu::pipeline::check_warm`). |

## Build

```
cargo build --release --locked -p larp
```
