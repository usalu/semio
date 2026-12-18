# Fleet monitoring: one view of every worker

Code root `HOSTS` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/🖥️hosts/`.

## 1. Inventory: what was measured before

| Signal | Where it already existed | Gap |
|---|---|---|
| Cores, load, CPU busy, memory, swap, disk free | The metrics collector (`🧰️framework/🔨️modules/🏃️process/🏗️build/📈️metrics`, ids `host.cpu.busy`, `host.cpu.load`, `host.cpu.cores`, `host.memory.*`, `host.swap.*`, `host.disk.*`) publishes binary ring files `origins/<o>/metrics/t0..t4.ring`; the `rates` section reads only counters | No reader shows the latest gauges per worker; the audit read JSON records only, hence "cores n/r" |
| Memory total, available, swap, pressure | `memory.json` (warden mirror, written at most every few minutes) | Slow and stale (often 10 to 15 min) |
| Cores, load, pressure, available MB, running, queued, headroom, worker state | Scheduler `/v1/fleet/load` (agent-reported) and `/status` (concurrency, running, headroom per worker, `origin` of Linux/Windows workers) | Only registered workers |
| Power | `fleet-power` sidecar | See below; nothing per machine |
| Thermal | nothing | whole gap |

`fleet-power` (module `🔋️power`) is a Shelly smart-plug service, not a host meter: observers poll the wall outlets (`v1/fleet/power/<observer>.json`, 15 s) and keep heartbeats plus a 15 min advisory correlation of outlet watts with worker CPU (`*.calibration`). Its inventory has no verified outlet-to-origin binding (candidates are "weak"), and it also runs the AC-recovery and power-cycle logic. So it gives fleet-level wall watts (about 320 to 460 W now) but no per-worker figure.

## 2. Design (schema-first)

- Schema `HOSTS/🧬️schema/🔣️.json` (closed): `Policy` (interval 30 s, live 120 s, offline 900 s, free thresholds), `PowerModels` (per-chip watt table), `Record` (the host sample), `Worker`, `Totals`, `Report`, `Messages` (en and de, no default language).
- Record `v1/origins/<origin>/host.json` (atomic tmp+rename, plus a local copy `.cache/f/host.json`): platform, model id and chip, cores and physical cores, load 1/5/15, CPU busy % (delta of `os.cpus()` times over the sample interval), GPU busy %, memory total/available/pressure/swap used/swap-out rate/compressed (the existing host capacity sampler `readHostSampleV1`), disk total/free of the worktree volume, power `{watts, kind: measured|estimated|unavailable, basis}`, thermal `{state, celsius, speedLimitPercent, source}`.
- Power sources, all sudo-free:
  - macOS measured: `ioreg -rn AppleSmartBattery` `PowerTelemetryData.SystemPowerIn` (wall input power in mW). It exists on the desktop Macs of the fleet (Mac Studio and minis, no battery needed). Estimated (Intel or no telemetry): idle + cpu x CPU% + gpu x GPU% (GPU from `ioreg -c IOAccelerator` "Device Utilization %") with a per-chip table in the schema (`basis` text: rounded from Apple's published idle/max figures, check against the wall outlets).
  - Linux measured: RAPL `/sys/class/powercap/intel-rapl:N/energy_uj` delta (wrap-safe), then hwmon `power1_average|input`, then battery `power_now`; else the generic x86 estimate.
  - Windows measured: `typeperf "\Energy Meter(RAPL_Package0_PKG)\Power"`; else the generic estimate.
  - Measured and estimated watts are never mixed: totals carry both.
- Thermal: macOS `pmset -g therm` (CPU_Speed_Limit; "no warning recorded" is nominal), Linux `thermal_zone*/temp` or hwmon, Windows `typeperf "\Thermal Zone Information(*)\Temperature"`; state nominal/fair/serious/critical/unknown from policy thresholds.
- Publisher: new sidecar `fleet-host` (`HOSTS/🛰️sidecar/🟦️.ts`, topology entry roles member+server, `onRetired: run` because a retired worker still serves offloaded jobs), same lease/record protocol as `fleet-power`. Probes in `HOSTS/📟️probe/🟦️.ts` read through ports, so tests replace the machine.
- Remote-execution running/concurrency is joined at view time from the scheduler, not published per origin: the scheduler is the single source of truth and 20 sidecars do not poll it.
- Coordinator view: `repo fleet status --section=hosts [--json] [--origin=<id>] [--state=free|busy|stale|offline|unknown] [--language=en|de]` (`HOSTS/⌨️command/🟦️.ts`, dispatched from `🚢️fleet-status/⌨️command/🟦️.ts`; the native Rust route does not claim an unknown section, so the TypeScript command answers). One row per worker: state, age, cores, CPU%, load, memory free/total, swap, disk, power with (m)/(e), thermal, RE running/slots, reasons it is not free (cpu, load, memory, pressure, thermal, disk, re-full, no-headroom). Totals: cores used/total/free, memory, watts (measured, estimated, wall outlets), RE running/slots/queued. Rows without a host record fall back to the scheduler row and the memory mirror and are marked `*`. `--json` prints the report validated against `Report`.
- Free means: fresh sample (at most 120 s), CPU below 60 %, load per core below 0.9, available memory at least 2 GiB with pressure normal, thermal not serious/critical, disk free at least 10 GiB, RE slots left and scheduler headroom.

## 3. Files

New, all under `HOSTS`: `🟦️.ts` (pure core), `🧬️schema/🔣️.json`, `📟️probe/🟦️.ts`, `🛰️sidecar/🟦️.ts`, `⌨️command/🟦️.ts`, `🧪️tests/🟦️.test.ts`, `🧪️tests/🐍️.py`, `🧪️tests/🧫️cases.json`.
Changed: `🚢️fleet-status/⌨️command/🟦️.ts` (dispatch), `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🗺️topology/🔣️.json` (sidecar `fleet-host`), `🗺️topology/🧪️tests/🐍️.py` and `🔁️replica/🧪️tests/🧷️sidecars.ts` (sidecar lists).
Ticket: `🗑️generated/fleet-monitor.sh`, `host-sample-once.ts`, `hosts-view-once.ts`, `golden.ts` (scripts), `fleet-monitor.jsonl`, `typecheck.txt` (outputs; delete the outputs when the ticket closes).

## 4. Tests

- `bun test HOSTS/🧪️tests/🟦️.test.ts`: 58 pass (power model rows, thermal rows, probe parsers, CPU and RAPL counters, six platform collect scenarios with fake ports, invalid-record rejection, report states, reasons, totals, golden report document, en/de texts, arguments, command with fake readers incl. scheduler outage, `--state`/`--origin`, exit codes).
- `python3 HOSTS/🧪️tests/🐍️.py`: independent oracle, 9 pass; it re-derives power, thermal, parsers, decisions and totals and validates records and the report with `jsonschema`. It caught one TS bug (empty `physicalcpu` read as 0).
- Topology suites: `🗺️topology/🧪️tests/🐍️.py check` ok, `🧷️sidecars.ts` 3 pass.
- `repo typecheck` over the five new files and the command: no error in them (one unrelated error in `💥️broken/🧪️tests`, owned by someone else).

## 5. Delivery

Replication carried the files. `restart-replica` through the mesh on m01..m08, m10..m13, m15, m16, m18, m20 (the daemon reads the topology only at start; m04, m07 and m20 had to be restarted a second time because their worktree had not yet received the topology edit at the first restart). g1-server: SIGTERM of its daemon, the supervisor started the successor, the sidecar started. m09, m14, m17 and m19 are not reachable through the mesh (never enrolled, stale entry, not in roster).

## 6. Live sample (`repo fleet status --section=hosts`, 01:50 UTC)

```
Fleet hosts at 01:50:05 UTC: 21 workers, 9 free, 6 busy, 1 stale, 4 offline, 1 without sample.
ORIGIN      STATE       AGE  CORES   CPU%    LOAD  MEM FREE/TOT  SWAP GB   DISK GB     POWER W   THERMAL RE RUN/CC WHY NOT FREE
g1-m01      free         27     12     51     3.5      7.2/16.0      0.3        29     24.1(m)   nominal        -
g1-m02      busy         27     10      6     1.7      7.2/16.0      0.1        33      2.1(m)   nominal     0/10 no-headroom
g1-m03      busy         30     10     92    14.8      7.1/16.0      0.6        50     29.8(m)   nominal     0/10 cpu,load,no-headroom
g1-m04*     busy         57     12      -     4.0      5.0/15.5      3.2         -         n/a   unknown     0/12 no-headroom
g1-m05*     stale       207      -      -       -     17.8/63.9        -         -         n/a   unknown        -
g1-m06*     offline   50219      -      -       -      7.9/16.0      0.0         -         n/a   unknown        -
g1-m07      free         26     10      6     1.3      7.1/16.0      0.0        79      3.1(m)   nominal     1/10
g1-m08      free          5     10     22     2.8      8.3/16.0      0.0        86      9.7(m)   nominal      0/-
g1-m09      no-sample      -      -      -       -             -        -         -         n/a   unknown        -
g1-m10      free         48     10     10     0.8      8.2/16.0      0.0        73      4.6(m)   nominal     0/10
g1-m11      busy         30     10      8     1.3      8.2/16.0      0.0        41      3.3(m)   nominal     0/10 no-headroom
g1-m12      busy          7     10     44     5.2      6.9/16.0      0.9        12     21.4(m)   nominal     0/10 no-headroom
g1-m13      free         70     10      9     1.6      8.6/16.0      0.0        68      1.7(m)   nominal     0/20
g1-m14*     offline   20172      -      -       -      7.2/16.0      3.7         -         n/a   unknown        -
g1-m15      free         21     10     21     5.1      7.6/16.0      0.2        47     20.6(m)   nominal     0/10
g1-m16      free         53     10     12     2.0      7.7/16.0      0.2        87      3.4(m)   nominal     0/10
g1-m17*     offline   20983      -      -       -      8.1/16.0      0.3         -         n/a   unknown        -
g1-m18      free         16     10     10     1.9      7.7/16.0      0.0        69     12.8(m)   nominal     0/10
g1-m19*     offline  799043      -      -       -      7.7/16.0      1.0         -         n/a   unknown        -
g1-m20      free         17     10      6     1.4      7.9/16.0      0.0        47      5.4(m)   nominal     0/10
g1-server   busy         10     10    100    38.4     14.5/32.0      0.6       267     40.8(m)   nominal      0/8 cpu,load
Cores: 44.6 of 154 busy, 109.4 free (15 workers reporting).
Memory: 119.2 GB available of 255.5 GB, 136.3 GB used.
Power: 182.8 W = 182.8 W measured + 0.0 W estimated (1 workers without figure); wall outlets 394.3 W (unattributed).
Remote execution: 1 running of 140 slots on 13 registered workers, 8 queued.
Power: (m) measured, (e) estimated from CPU and GPU use by a per-model watt model. Age in seconds; a sample older than 120 s is stale, older than 900 s offline.
Rows marked * have no host record yet; cores, load and memory come from the scheduler and the memory mirror.
```

Live host records arrive from 14 of 21 origins (m01, m02, m03, m07, m08, m10, m11, m12, m13, m15, m16, m18, m20, g1-server). Measured power on all 14 (ioreg telemetry): 1.7 W to 41 W per machine, 183 W summed against 394 W at the wall outlets (outlets also feed switches and unmapped devices, and `SystemPowerIn` is the machine only).

## 7. Monitor loop

`🗑️generated/fleet-monitor.sh` runs `repo fleet status --section=hosts --json` every 60 s and appends one JSON line `{sampledAt, ok, report}` to `🗑️generated/fleet-monitor.jsonl`; it is running in the background (first 36 samples used the same view through a direct script before the sealed snapshot was promoted; 37 of 37 ok).

## 8. Gaps

- m04 (the Linux box, registered as origin g1-m04), m05 (Windows candidate; its daemon is parked, store unreachable), m06 (retired) publish no host record: the m04 `restart-replica` returns the same pid and its `fleet-host` role never appeared; its logs are not readable through the mesh gate. Linux RAPL (often root-only) and Windows typeperf paths are covered by fake-port tests only, not yet by a live machine.
- m09, m14, m17, m19 unreachable; they show as no-sample or offline with the old memory mirror.
- Hosts view is TypeScript only (the native route names `hosts` as a delegated section and leaves it to the TypeScript command). Help text, catalogue (`--section` and `--state`), the MCP `fleet_status` tool and the summary totals line were done in `headroom-flapping.md` (part 2). `repo fleet hosts` as own subcommand stays out.
- The per-chip watt table is approximate (marked estimated); the wall outlets cannot yet calibrate it because outlet-to-origin binding is unverified. Only Apple Silicon telemetry is measured, all 14 live machines use it, so no estimate has been exercised live.
- The scheduler flag `no-headroom` flips often and dominates the "busy" reasons of idle machines; it comes from the scheduler's memory admission, not from the host sample.
- Sample cost: about 5 short processes (`ioreg`, `pmset`, `vm_stat`, `sysctl`) every 30 s per machine. m12 once showed a 126 s old sample under heavy load (stale).
- Ticket not closed by me.
