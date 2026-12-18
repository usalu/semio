# Fleet Machine Power, Resources, Storage and Cache Controls

**Status.** Every fleet machine now has a row in the worker status view with its Shelly outlet and power draw, CPU, memory, disk and repo storage (total and cache). This machine adds a detailed storage breakdown and controls to clear caches by category or per plugin. The view is available in the macOS menu bar client (menu line plus the Machines and Storage tabs), the Windows tray client (same tabs and menu line, compile-checked only) and the headless `repo` CLI. Linux is handed off in [linux-worker-handoff.md](./linux-worker-handoff.md).

**Host.** g1-server, macOS 27.3 (26C62), arm64.

## How it works

| Piece | Where | What |
|---|---|---|
| Overview contract | `👷️worker-status/🧬️machines.json` | one row per origin: `power`, `cpu`, `memory`, `disk`, `storage`, each with `atMs`; `outlets` lists every outlet, bound or not; `partial` when a reader was late or failed |
| Aggregator | `👷️worker-status/🟨️machines.mjs` (+ `.d.mts`, `🧪️machines.json`, `🧪️machines.test.ts`) | joins roster platform, `ready.json` host, power, resources and storage by origin; each reader has a budget |
| Power | `👷️worker-status/🔌️power/` | the freshest reading per outlet from the existing `🔋️power` observer snapshots (`v1/fleet/power/<observer>.json`); binding comes from the declared `🔣️plugs.json` (with evidence) or an unambiguous `🔋️power` calibration candidate; read-only |
| CPU and memory | `👷️worker-status/🌡️resources/` | `memory.json` plus a new decoder for the metric rings `metrics/t0..t4.ring` (no reader existed before; cross-checked against an independent whole-file decoder on a live ring) |
| Storage and clears | `👷️worker-status/💽️storage/` | per-origin totals from `partitions.json`; a local breakdown by category (cache, source, state), the `.cache/b/*` partitions and the plugins; a closed catalogue of 11 clear targets running only the existing collectors and their guards; plans are dry runs with `exact` and `partial`; clears stream progress and can be cancelled; `freedBytes` counts only attributed bytes, the volume change is reported separately |
| Service ops | `🧬️service.json`, `🟨️status.mjs` | `machines`, `storage`, `clear-plan`, `clear` (with optional `scope`); every clear is audited in `access.jsonl`; a drain past its deadline cancels in-flight work |
| CLI | `👷️worker-status/📜️script.ts`, `💽️storage/🟨️.mjs` | `machines`, `storage`, `clear-plan <target> [<scope>]`, `clear <target> [<scope>]`; the storage CLI also runs under the raw runtime for the Windows client |
| macOS client | `🍎️macos/main.swift`, `WorkerStatus.swift`, `Resources.swift` | menu line "This machine · W · CPU · memory"; Machines tab (unbound outlets listed too); Storage tab (categories, targets with Preview/Clear…/Cancel, plugin table with "Clear selected plugin…"); the installer builds every `.swift` file |
| Windows client | `🪟️windows/Machines.cs`, `Storage.cs`, `Program.cs`, `Install.ps1` | the same tabs and menu line, `--verify-machines`; compiles with 0 errors (`csharp-check/check.sh`, net48 reference assemblies) |

**Unused plugins.** Plugins share one hoisted, sealed dependency generation, so their packages are never removed; each plugin's exclusive packages are shown for information only. The `plugin-outputs` target clears a plugin's rebuildable caches: git-ignored build outputs below `✏️s/🔌️plugins/<id>`. Held, young (under 12 hours), tracked and replicated outputs are kept. It clears one chosen plugin, or, without a scope, every plugin unused for 14 days (`unusedDays`).

## Verification

**Tests (`repo test-file`, Ajv as independent validator).** All pass:

| Suite | Result |
|---|---|
| status | 8/8 |
| machines | 3/3 |
| lifecycle | 4/4 |
| activity | 1/1 |
| topology | 2/2 |
| power | 6/6 |
| resources | 7/7 |
| storage | 9/9 |
| mesh | 47/47 (was 40/47 at the start) |

Typecheck of the touched files: 0 errors. The Swift client compiles without warnings and passes its fixture self-test.

**Live, g1-server:**
- `machines` over the installed service: 21 machines and 23 outlets in 0.08 s, 12 with a bound power reading. The headless CLI gives the same.
- `storage`: 38.7 GB repo, 36.6 GB of it cache, 15 categories, 36 plugins, 11 targets. Plans and a scoped plugin plan work (🔱️trinity 544,768 B; all unused plugins together 1.44 GB).
- One real clear, `run-logs`, which the fleet already clears automatically: progress streamed, audited, 8.16 GiB removed. The earlier plan had undercounted, and plans now report `exact:false` and `partial` when they hit their budget.
- The client was reinstalled through the lifecycle. After a failed start, install automatically restored the previous version.

## Fundamental issues found and fixed on the way

- **Fleet gate `collect` crashed on every machine** (`Spread syntax requires ...iterable`). The emergency collector read 5 lease-layout fields that the mesh policy lacked. I added them (`.cache/b/l`, `m/data`, `fixed.dmg`, `fixed.dir`, `image.json`). Its "freed" figure also counted other processes' disk activity; it now counts only claimed bytes. A fixture wrongly retained the dependencies image.
- **Held build outputs could be deleted.** `lsof -F` escapes non-ASCII bytes, so in this emoji-path repo the holder check never matched. Fixed and tested.
- **g1-server telemetry stalled from 12:34 to 15:11.** The `ready` role crash-looped on a concurrent half-applied refactor. It recovered when that refactor landed; nothing needed restarting. See [g1-server-telemetry-stall.md](./g1-server-telemetry-stall.md).
- **The Linux Steam machine's outlet was missing from the fleet power inventory** (`v1/fleet/power/inventory.json`). Added, so it is measured.
- **No worker could register with the build scheduler, so every `fleet run` was refused** (`worker-registration-missing`). `cacheAreaHomeV1` treated the dependencies cache partition as detached unless it was a mounted image, but it is now a `fixed.dir` directory partition. Fixed with a regression test; workers register again. See [scheduler-registrations.md](./scheduler-registrations.md).
- **The service could chmod an arbitrary parent folder** when the socket path was overridden. It now only tightens its own folder.

## Not done or pending

- **Power bindings: 16 of 21 machines have a live reading.** Every metered outlet that draws power is attributed. A 40-minute passive correlation of outlet watts against each worker's 1 s CPU ring, assigned one-to-one (`pulse-correlate.mjs`, `pulse-assign.mjs`), confirmed all 9 calibration pairs and added g1-m10, g1-m12 and g1-m16. All 12 are pinned in `🔌️power/🔣️plugs.json` with `correlation` evidence (r 0.34–0.86; the best wrong outlet never exceeds r 0.19). A 10-minute control run reconfirmed m12 and m18. Gate-driven pulses (`pulse-gate.sh`, `pulse-lockin.mjs`) were too weak (gate `status` is cached, `collect` is mostly I/O), and fleet-run pulses stay blocked by worker readiness.
  The five without a reading are explained by the hardware:
  - g1-m08 is up and drawing power but correlates with no metered outlet (r ≤ 0.08), so it is on an unmetered socket.
  - g1-m17 is likely the same: it correlated with nothing while its telemetry was fresh, and its telemetry is now stale.
  - g1-m06 (SSH refused, 5 h stale), g1-m09 (never enrolled) and g1-m19 (last seen 8 days ago) are off. The remaining 7 metered outlets all read 0 W or are switched off.
  - **Checked physically** (`power-on-identify.mjs`, 18:23–18:46):
    - Each of the 4 switched-off outlets (`e8f60a6396c8.3` "-04", `e8f60a63969c.0` "-05", `e8f60a63969c.3` "-08", `d885acf15258.3`) was switched on, one at a time, for 3 minutes. Each stayed at 0 W, and each was switched back off.
    - The 2 outlets that are on at 0 W but have used energy before (`d885acf15258.1` and `.2`) were checked for 30 s of zero draw, cut for 10 s and restored. Nothing drew power within 3 minutes, and no candidate origin came alive.
    - The outlet that never drew any energy (`d885aced6718.1`) was left alone.
  - **Result:** all 23 metered outlets are accounted for. 16 are bound to running machines; 7 are empty or have nothing behind them that starts on power. g1-m06, g1-m09, g1-m19, g1-m08 and g1-m17 are not connected to any metered Shelly outlet; this is physical cabling, not software.
  - **To meter them:** plug them into the empty outlets above and run `pulse-correlate.mjs sample 2400`, then `pulse-assign.mjs 0.3 0.15 --write`. They are then bound with evidence like the other 12.
- **The power monitor was blind to strip `d885acf15258` (including g1-m01).** Channel 1 of that strip lost its configured name on the device, while the inventory still pinned "…-10". `readDevice` failed the whole strip on that one identity mismatch. Fixed in two places: the inventory entry now matches the device, and `🔋️power/🔌️shelly/🟦️.ts` now leaves only the mismatched outlet out, still rejecting when no outlet matches (Shelly client tests 58/58 with `node --test`).
- **Low disk.** The fixed gate `collect` ran on three workers. On g1-m04 it freed 10.99 GB (33.6 → 44.6 GB). On g1-m08 it freed 0.31 GB (12.4 GB free, still below its floor: 24.7 GB of retained births and 24.6 GB of build images are protected by policy). On g1-m14 it freed 2.9 MB (28.9 GB free, above its floor; 18.4 GB of build images are held by the repo cache owner). The signed `fleet collect` request freed nothing on g1-m14 because its unit-cache class failed. See [fleet-runs-unblock.md](./fleet-runs-unblock.md).
- **Fleet runs are still refused for every worker** (`worker-checkout-unavailable` / `worker-unknown`), so the remaining machines can't be pulse-bound. Worker readiness fails for reasons outside this ticket: "Existing lease database required" on m03, m15 and m20 (another session is patching `📥️preflight.ts`), a case-sensitive filesystem is required for the directory partition on m02 and m16 (needs a design decision on macOS), ambiguous native storage backing on m14, a missing `image.json` on m17, a memory reservation on m07, and probation or retirement on m08, m10, m11, m13 and m18.
- **Not observed or not run.** The menu bar and window visuals and keyboard navigation were not observed. The Windows tabs have not run on Windows. Fleet-wide per-category storage is not published by machines; only totals and cache are.
- **The `repo` launcher was rebuilt at 15:23** and lost its Documents consent. Until the dialog was allowed, newly started launchd `repo` jobs hung in `dyld`. That consent has since been granted. A `SecurityAgent` dialog was in front at about 16:00; its origin is unknown.

## Changed files

Created:
- in `👷️worker-status/`: `🧬️machines.json`, `🟨️machines.mjs`, `🟨️machines.d.mts`, `🧪️machines.json`, `🧪️machines.test.ts`
- `🔌️power/*`, `🌡️resources/*`, `💽️storage/*`
- `🍎️macos/Resources.swift`, `🍎️macos/main.swift`
- `🪟️windows/Machines.cs`, `🪟️windows/Storage.cs`
- in the ticket folder: `linux-worker-handoff.md`, `pulse-bind.mjs`, the probe scripts, `csharp-check/`

Modified:
- `👷️worker-status/`: `🧬️service.json`, `🟨️status.mjs`, `📜️script.ts`, `🧪️status.test.ts`
- `🍎️macos/WorkerStatus.swift`, `🍎️macos/🟦️.ts`
- `🪟️windows/Program.cs`, `🪟️windows/Install.ps1`
- mesh: `🟨️.mjs`, `🟨️.d.mts`, `🧬️schema/🔣️.json`, `🧪️tests/🧫️fixtures/image-retirement.json`
- `🧹️build-outputs/🟨️.mjs`
- `🤝️shared-worktree/README.md`

Store:
- `v1/fleet/power/inventory.json` (one outlet added)

## Shutdown-based plug mapping (aborted, 2026-12-17 22:00–22:50)

- Goal: shut each Mac mini down (except g1-m04, g1-m05, g1-m12), see which outlet stops metering, cut it, check nothing else went off, restore it and confirm the boot.
- Remote shutdown is impossible from g1-server:
  - port 22 is closed on the minis;
  - sudo needs a password;
  - the fleet mesh key is forced to the closed gate verb set, which has no shutdown verb;
  - only g1-m01/02/03/07/15/16 answered the mesh probe.
- The chosen route was manual shutdowns watched by `shutdown-watch.mjs`, which pairs a falling outlet with the machine that stopped answering ping, then cuts, checks, restores and waits for the boot. No shutdown happened in 45 minutes, and the user aborted the mapping. No outlet was switched.
- Observations:
  - Strip `semio-01-p4-g4-01` (`e8f60a6396c8`, 192.168.178.155) was off the network from about 21:32 to 22:35. On return it read 14.3 / 9.5 / 12.5 / 2.4 W.
  - The wiring has changed since the afternoon correlation:
    - `e8f60a63969c` ch0 and ch3 now draw about 3.5 W (they were empty);
    - `d885aced6718` ch1 now draws 3.3 W (never used before);
    - `d885acec7c04` ch2 (correlated to g1-m14) is switched off at 0 W.
    - The correlation bindings in `🔌️power/🔣️plugs.json` for g1-m14, and for whichever machines were moved, are therefore suspect.
  - Outlets that were already off and were left untouched: `d885acec7c04` ch2, `d885acf15258` ch3.
- Rerun: `repo ./shutdown-watch.mjs <out.jsonl>` in this ticket, then shut down minis one at a time, about 3–4 minutes each.
