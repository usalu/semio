# NFS getattr flood on the hub, 2026-12-30

Short answer: the largest periodic caller is the native replica daemon (Rust) on each worker, which stats every origin's `head.json` four times a second. The macOS mount options turn each such stat into about four getattr. The estimate explains **at most about half to 70 %** of the measured rate. The rest is not attributed.

## Measured

`nfsstat -s` on the hub (server totals, per second):

| When | getattr | lookup | read | access |
| --- | --- | --- | --- | --- |
| about 05:00, 20 s | 11 293 | 1 674 | 1 996 | not taken |
| about 05:07, 30 s | 11 779 | 2 132 | 1 255 | 644 |
| reported by the brief | about 17 000 | 2 500 | 1 900 | |

- `nfsd` 46 % of one core at 05:07.
- Clients: 18 established connections on port 2049, 17 Macs and one Windows machine (192.168.178.64, under 1 KB/s). Bytes received per Mac over 30 s: 130 to 1 310 KB/s, no single dominant machine.
- sshd refuses on every client address, so no client-side measurement was possible. `/dev/bpf0` is root only.
- Census (`ls -f`, entries without `.` and `..`): origins 23, heads 30 (with `._` files), fleet 13, native 2, intents 7, deletes 38, snapshots 21, tmp 34, blobs 256 (fan-out only), fleet/fetch 256, fleet/power 248, fleet/setup 105, fleet/lag-snapshot 56, fleet/mesh/roster 114, origins/g1-m16 266, origins/g1-m10 193. Agent-mesh: 291 commands (285 of g1-server), 377 events.
- `activity.json` of the workers: several turns last 60 to 140 s (publish) or 15 to 35 s (follow), others 1 to 4 s.

## Callers found (read from source; rates are inferred)

Calls per stat: `acdirmin=0,acdirmax=0` makes the client ask every directory of a path again. `v1/origins/<o>/head.json` is root, `v1`, `origins`, `<o>`, plus the file once a second: about 4 getattr. The measurement recorded in `🗺️topology/🟦️.ts:204` agrees (65 NFS calls/s for four heads polled four times a second).

| Rank | Caller | file:line (under `🔨️modules/`) | Interval | Store work per round | Calls/s per worker | Fleet (17 Macs) |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | replica reading round (Rust) | `🤝️shared-worktree/📒️journal/🔭️rounds/🦀️.rs:15` `read_all`, `📖️read/🦀️.rs:35` `read_head`; asked again after each fold, `🔁️replica/⚙️engine/🦀️.rs:264`; paced by `pollMilliseconds` 250 | up to 4/s | 1 stat of `origins`, 23 stats of `head.json` | up to about 390 | up to about 6 600 |
| 2 | replica fleet view (Rust) | `🔁️replica/🏃️daemon/🛡️fleet/🦀️.rs:42` `watch_store` | 5 s | flat heads, 23 attestations, retirements, refusals | about 50 to 80 | about 1 000 |
| 3 | agent mesh in the `fleet-host` sidecar (TypeScript) | `📮️agent-mesh/🛰️service/🟦️.ts` `receiveAgentMessagesV1`, `🏪️store/🟦️.ts` | 5 s | 23 `readdir` of `origins/<o>/agents/commands` | about 25 | about 400 |
| 4 | replica retirement and store probe (Rust) | `🔁️replica/🏃️daemon/🦀️.rs:449-450` | 0.5 s, 1 s | `retired.json`, store root | about 10 | about 170 |
| 5 | fleet healer (`fleet-mesh`, .mjs) | `🔁️replica/🧷️sidecars/🚑️healer/🟨️.mjs` `healRoundV1` | 120 s ± 30 s | a few files per origin, audits | about 10 | about 170 |
| 6 | fleet-power, host record, compile health, ready loop, peer count | `🔋️power/🛰️sidecar.ts`, `🚢️fleet-status/🖥️hosts/🛰️sidecar/🟦️.ts`, `🏥️compile-health/🔣️.json`, `🧷️sidecars/🚀️slots/🦀️.rs:48` | 15 to 120 s | a few files | below 10 together | below 170 |

`worker-status` service and the `build-agent` sidecar were not examined to the end; no store loop with a short interval was found in what was read.

## Does it add up?

Periodic callers: at most about 500 calls/s per worker, about 8 500 for the fleet. That is at most 70 % of 11 500 and 50 % of 17 000. The real share is lower: a daemon does no new reading round while a turn is busy publishing, and such turns of 60 s and more were observed.

The rest (3 000 to 10 000 per second) is **not attributed**. Inferred candidate: path revalidation of event-driven work. The server sees 1 700 to 2 500 lookups, 1 300 to 2 000 reads and 650 access calls per second; each new blob or segment opened under `v1/blobs/xx/` costs several directory getattr with these mount options (apply and publish of the replica).

## Repairs

### A. Rust, the cause itself (described, nothing built)

`read_all` should use the flat heads that already exist (`v1/heads`, `read_flat_heads`, `📖️read/🦀️.rs`):

1. One `read_flat_heads` per round (one stat of `v1/heads`; a listing only when it changed).
2. Skip an origin when its flat head equals the cursor (segment and bytes) and its `head.json` was looked at within `headRevalidateMilliseconds` (5 s). The flat head is only a hint written after `head.json`, so the 5 s stat stays.
3. Cache `list_origins` for the same time without the stat.

Expected per worker: about 390 to about 40 calls/s plus the heads that did change. No added delay, no remount. Test: a shared fixture (cursor, flat head, age → read or skip) for Rust and a Python oracle. Needs a native publish, which is held.

### B. TypeScript, the amplifier: stage `macos-directory-cache-stage`

`~/.local/share/semio/macos-directory-cache-stage` (4 files):

- macOS mount options `acdirmin=0,acdirmax=1` instead of `0,0`.
- The preflight accepts a mounted cache lifetime shorter than the expected one (it is fresher), so workers still mounted with `acdirmax=0` do not turn `fail`. A longer one still fails.
- Tests and the README row follow.

Expected (inferred, **not measured**): a directory that just changed is still asked again at once; unchanged ancestors are asked at most once a second. Idle polling per worker falls from about 390 towards 50 to 100 calls/s, and blob paths gain the same.

Costs and limits:

- It reverses a decision recorded as measured in the README and the topology test: a replaced head was seen after 2 ms with `0,0`, after 446 ms median with `actimeo=1` (which also sets `acdirmin=1`). `0,1` was never measured.
- It changes nothing until a worker is mounted again. Mounting needs `sudo` or a new setup run on each worker: **needs the user**.
- Recommendation: try it on one worker with `nfsstat -c` before and after, and measure the head delay, before landing for all.

Tests, `🗺️topology/🧪️tests/🟦️.ts`, `bun test` niced:

| Run | Exit | Result |
| --- | --- | --- |
| red: staged test against live sources | 1 | 70 pass, 12 fail |
| green: staged test against staged sources | 1 | 75 pass, 7 fail |

- The 5 tests that turn green: mount plan of every group, macOS group server, facts quoting, macOS directory attributes, macOS worker judged through mount and nfsstat.
- The other 7 fail in both runs: the preflight reports a `watchdog` check that these tests do not expect (the five error texts read say so directly, the other two are inferred to follow from it). Already red on live, not mended here.
- Run in a scratch mirror of the repository (symlinks to live, the 4 files copied), not through `repo stage test`: the job waited about 40 minutes for a `hub-slot.py` slot and was withdrawn. One single test file, no slot taken.
- Not run: `repo stage test`, `repo stage typecheck`, `repo land check`, the Python oracle of the topology.

## Still unknown, and how to settle it

- Who makes the unattributed share. Either of these names it in a minute; both need the user's password: on one worker `sudo fs_usage -w -f filesys | grep semio-store` (process and path per call), or on the hub `sudo tcpdump -i en0 -s 256 -c 50000 -w nfs.pcap port 2049`.
- Why the brief saw 17 000 and this session 11 300 to 11 800.
- The mount options actually in effect on the workers (not readable from the hub).
- Effect of A and B on load: not measured.
