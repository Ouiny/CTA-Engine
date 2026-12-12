# Claude Theft Auto engine (LarpCity line)

This is a fork of [LarpCity](https://github.com/larpcity/larp), under the same licence (GPL-3.0, see `LICENSE`). It carries the changes of the larp-amd based Claude Theft Auto engine onto LarpCity's releases.

LarpCity makes one release branch per GPU family, each built with the same command; the build's name comes from `LARP_BUILD` at compile time. Our changes are the same commits on each:

| Branch | Based on | Upstream build |
|---|---|---|
| `cta-city` | tag `v1.3.0` (`f2d29fea`) | NVIDIA and others (stable) |
| `cta-city-amd` | `release/amd-v1.3.0` (`5abf5e33`) | AMD |
| `cta-city-arc` | `release/arc-v1.3.0` (`77a1099e`) | Intel Arc |

## What this fork changes

| Date | Change |
|---|---|
| 2026-12-10 | `larp warm`: makes the host pipelines earlier runs listed with no title running, printing `warm <made> / <of>` as it goes and `warm done <made> / <of> in <s> s` at the end (`apps/larp/src/warm.rs`, `larp_gpu::pipeline::warm`). |
| 2026-12-10 | `larp warm --check`: prints `warm check <missing> / <of>`, how many of those pipelines have no blob on disk, without making any (`larp_gpu::pipeline::check_warm`). Translations come from the shader cache only (`larp_pipeline::lookup_only`), and the warm manifest is asked before a pipeline is described. |
| 2026-12-10 | A compute pipeline only named by `warm --check` is passed over, not said as refused (`pipeline/host.rs`). |
| 2026-12-10 | Pads: a pad reads at rest while another process's window is in front (a launcher's menu shown over the title no longer drives the title behind it), and until its buttons are let go once the title's window is back. `LARP_PAD_BACKGROUND=1` gives the pads always, as before (`larp-hle`, `modules/gameinput`). |
| 2026-12-11 | Frame generation's pictures reach the screen with a card that is busy all the time. The swap chain is made on a queue of its own, of high priority (`Host::present_queue`), and the generated picture and the title's own are shown there from when the card has made the generated one, a step apart (`dlssfg.rs`, `Held`, `pace_held`), not behind the title's next frame on the graphics queue, where both were ready together and Windows discarded one of each pair (PresentMon, RX 7800 XT at 100%: 40 to 53 pictures displayed a second of 70 to 83 sent before, 66 to 85 of 68 to 87 after). The swap chain's buffers are written on that queue alone: the present's copy writes a picture of ours that it copies into the buffer (`Host::present_staging`). `LARP_PRESENT_QUEUE`: `1` on, `0` off; unset, on for an AMD card (the one it was tried on) and for an NVIDIA card (never run there: to be tried), off for others. Not used with Streamline's frame generation. |
| 2026-12-12 | LarpCity v1.3.1 merged into each branch (the tables above name the 1.3.0 bases the fork started from). |
| 2026-12-12 | Achievements kept on the PC, asked for with `LARP_ACHIEVEMENTS=1`: the title is told the console has internet access, since it reports nothing otherwise, while the network stays blocked as ever. The request it then asks a token for (a `POST` to the achievements service's `/update`) carries which achievement and how far; that is read and written to `achievements.txt` beside the saves (id, percentage, Unix seconds). The token is still refused and nothing leaves the machine (`larp-hle`, `modules/achievements.rs`, `xuser.rs`, `xnetworking.rs`). Tried on one AMD card with one title. |
| 2026-12-12 | `LARP_ONLINE_PROBE=1`, a trial switch: the same answer about internet access, and each service call the title then tries is logged at `INFO` as `online probe: …`. |

Run `larp warm` with the environment of the runs it is for: a translation switch changes what is made. The settings menu's choices (`settings.ini`, applied to the environment by `larp run`) are not applied by `larp warm`, so a choice that only the menu sets can make the warm manifest's identity differ from the game's; the game then describes those pipelines again instead of skipping them by the manifest (nothing is wrong, the shortcut is lost).

## Build

```
cargo build --release --locked -p larp
```

With `LARP_BUILD` set to the build's name (for example `v1.3.0-amd`) for a named build; `dev` without it.
