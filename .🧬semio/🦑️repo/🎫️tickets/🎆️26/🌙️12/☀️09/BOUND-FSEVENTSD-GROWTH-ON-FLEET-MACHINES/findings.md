# fseventsd growth on fleet machines: findings, fix, proof (g1-server, 2026-12-09)

All numbers were measured on g1-server without root (no `sudo`, no `fs_usage`, no `vmmap` of fseventsd). The raw outputs sit in `🗑️generated/` until the ticket closes. The probes stay in the ticket folder: `root-stream-census.ts`, `data-volume-census.ts`, `subtree-census.ts`, `stopped-client-probe.sh`, `stream-churn-probe.ts` and `sample-fseventsd.sh`.

## 1. What fseventsd did on Dec 9 (unified log, 3 days, `log show --predicate 'process == "fseventsd"'`)

| time | signal |
|---|---|
| 04:31 to 06:50 | `DI_IGNORE_ME`: 33 to 38 devices; shard and lease images (`no_log`) attach and detach every few minutes |
| 06:02:38 | `event table has grown too large. (filled 196608 / mask 0x3ffff)`: the in-memory coalescing table of the logged volumes overflowed (more than 196k distinct paths in one flush window) |
| 06:03:17 | `SLOWDOWN: client … (pid 60842) sleeping due to too many errors` |
| 07:03 to 07:46 | **447,503** × `client_buffer_flush: sending client … USER DROPPED event to pid 25814`. The client was **`mdsync`** (Spotlight's sync helper, `com.apple.spotlightserver:SyncInfo`). It was asked to scan the Data volume (16.9 M files, 10.7 M directories) from FSEvents history 21,630 s back ("Waiting for history … History needs another callback"), could not keep up and logged 1.7 M lines itself |
| 11:31, 14:05, 14:43 | `out of sync with volume, destroying old logs`, `Could not open logging directory`, `Failed to load UUID`: log rebuilds of logged volumes |

The warden log shows the same daemon at 59,392 MB on an earlier day (pid 31607) and `mds_stores` at 28,672 MB. Its non-interactive `sudo -n killall` was refused each time ("allow … with visudo").

**Reading:** the growth comes in episodes, and its trigger is volume-history work. A burst of distinct paths on a logged volume overflows the event table. Spotlight's mdsync then replays hours of that history and falls behind, and fseventsd keeps retaining and dropping events for it. The input that we control is the number of **distinct paths written on the logged Data volume**.

## 2. Who subscribes, and what reaches them

- fseventsd logs every new client: 3,000 `fsevent_add_client` in 3 days. Each replica daemon start made about 17 to 25 (bun recreates its single merged FSEventStream once per registered recursive root). That matched one daemon generation every 20 min. Other clients: git `fsmonitor--daemon` (one stream on the worktree root), GitKraken, Spotlight (`mds`, `mdsync`) and test processes.
- **Worktree-root stream census** (60 s, `root-stream-census.ts`): 15,978 events (266/s). Of those, **99.9 % come from `.cache`**: `.cache/scratch` 6,275, `.cache/b/r/m/u` 4,837 (a DMG volume), `.cache/b/p/m/fleet` 3,613 (a DMG volume) and `.cache/f` 1,148. Source edits were 1 to 3 per minute. Events of DMG volumes mounted below the root **are** delivered to a root stream (`no_log` only stops logging), so git fsmonitor and GitKraken carry the whole build churn.
- The replica watcher itself is right. It watches the root shallowly plus one recursive watch per top-level directory, with `.cache`, `node_modules`, `target` and ticket `🗑️generated` excluded (lane FE added nested drops), so it never sees image churn.

## 3. Logged churn on the Data volume (5 min, `data-volume-census.ts` over `~`, `/private/var/folders`, `/private/tmp`)

Total 611,243 events (2,037/s), of which 65,899 (**220/s**) were on the logged Data volume. The rest was on `no_log` images: `~/.lv/o` 1,229/s, `.cache/b/r/m` 412/s, `~/.cache/semio` 132/s.

| logged writer | events/s | what it is |
|---|---|---|
| `.cache/f/code` | 70 | `sealCodeV1` copies the whole daemon closure (about 3,500 files) into a new `.cache/f/code/<digest>/files` for every self-checked digest and prunes the old one: about 10k distinct new paths per seal |
| `.git/objects` | 54 | loose objects. **502,821 loose objects (5 GB), 459,575 of them already in the pack** (`prune-packable`). They are replicated fleet-wide (`objects/**`), `gc.auto=0` and `consolidate` only retires packs, so the pile only grows, on every machine |
| `~/Library/Caches/semio/host-capacity` | 51 | capacity gate ledger lock (`lock/owner`, `.ledger-N-N/owner` renames, about 9 acquisitions/s by queue waiters) and warden state rewrites |
| `/private/var/folders` | 24 | system temp |
| `.cache/f/sidecars`, `boot`, `remote-cache-client`, `ready` | about 10 | 1 Hz rewrites (atomic rename with random temp names, so every write is a new distinct path) |

## 4. Experiments (what is **not** the cause)

- **A paused client** (one root stream, SIGSTOP for 4 min at 266 events/s): fseventsd RSS 9.1 → 7.2 MB. No growth: fseventsd drops events for a client that doesn't read (the `USER DROPPED` above).
- **Stream churn** (400 create/close cycles of a recursive watch): footprint 3,952 → 4,048 KB. No per-client leak.
- **Image markers**: all 17 mounted images below the worktree, `~/.cache/semio/cas` and `~/.l-H403/…` carry `.fseventsd/no_log` and `.metadata_never_index`, and fseventsd confirms `Logging disabled (no_log) completely` for them.
- **Spotlight content indexing of the worktree**: hidden folders (`.cache`, `.git`, `.🧬semio`) hold 0 items. The visible source tree holds 183k items, but 0 were indexed in the last 2 h although 116 files changed, so content indexing is not fed by the churn. The `.metadata_never_index` at the worktree root has no effect as a marker (Spotlight honours it only at a volume root). What hurts is mdsync's **volume history replay**, not content indexing.
- `git fsmonitor--daemon` memory is already bounded (stopped above 256 MB every 5 min). Killing it does not shrink fseventsd, which keeps its heap until it restarts.

## 5. Recovery gap found and fixed

A restart of fseventsd (manual `sudo killall`, the warden's `sudo -n killall` where permitted, a crash or launchd) leaves every open stream silent:
- The replica found out only after two missed canary probes plus a 60 s resubscribe cadence, and this morning not at all, because it needed a daemon restart.
- **git's fsmonitor daemon keeps serving `git status` of GitKraken, editors and agents from a dead stream, so the answers are stale.** The replica's own git runs pin `core.fsmonitor=false` and are not affected.

**Fix (schema-first, TS + Rust + Python oracle):**
- `🎣️tiers/🧬️schema/🔣️.json`: `EventDaemonPolicy` (platforms `darwin`, program `fseventsd`, listing `ps -axo pid=,lstart=,comm=`, every 15 s, 10 s timeout) and `EventDaemonCase` with 8 shared vectors (`eventDaemons`).
- `🎣️tiers/🟦️.ts`: `EVENT_DAEMON_POLICY_V1`, `eventDaemonGenerationV1` (pid and start time, so a reused pid still counts as new; exact program base name; lowest pid) and `eventDaemonStepV1` (an unreadable listing keeps what is known, the first generation is the baseline, any different generation is a restart). Rust twins `event_daemon_policy`, `event_daemon_generation` and `event_daemon_step` are in `🎣️tiers/🦀️.rs`.
- `🔁️replica/🟦️.ts`: `daemonProbe` on the heartbeat, read without root through `runHostCommandV1`, injectable for tests (`ReplicaOptionsV1.eventDaemon`). On a new generation it:
  - resets the canary to proving;
  - resubscribes at once (`resubscribed`, reason `event-daemon-restarted`);
  - stops git's fsmonitor daemon of the worktree (`repaired`, reason `fsmonitor-stale-stream`), so that the next git query starts a fresh, subscribed one.

  The dead-canary resubscribe (lane PL) now shares the same `resubscribeNow`.
- **Tests:**
  - Python oracle (`🧪️tests/🐍️.py`, independent `time.strptime` parsing, jsonschema shape): 81 vectors, 0 mismatches.
  - TS tiers suite: 101 pass. The 1 failure is the existing `.claude/settings.json` hook test, unrelated: the settings file has no `hooks`.
  - Rust `semio-framework-replica-tiers --lib`: 13 passed, including `a_new_event_daemon_generation_is_a_restart_of_the_shared_vector`.
  - Replica `🐤️recency.ts`: 11 pass, including the new test "a daemon that sees a new generation of the event daemon … subscribes again at once".
- **Not done:** the Rust daemon (`🏃️daemon/📡️tiers`) does not call `event_daemon_step` yet. It does not run on the macOS machines; the TS daemon does.

## 6. Proof on g1-server

fseventsd was restarted at 22:36 (pid 71404) by someone else. `sample-fseventsd.sh` samples the physical footprint and compressed memory (`top -stats mem,cmprs`; `ps rss` misses compressed pages) every 30 s. See the table at the end of this file.

The proof is honest about its limits. The steady fleet workload (2,000 events/s routed, 220/s logged, 17 to 25 clients per daemon generation, cargo and test lanes) does not grow fseventsd: it stayed flat at about 4 MB for the whole window. The growth needs one of the episodic triggers in section 1, which no hour can be promised to contain. The recovery path in section 5 is what keeps workers autonomous once a trigger happens and an administrator-permitted restart, or a reboot, clears the daemon.

## 7. Remaining causes we own (ranked, not changed here; one lane each)

1. **Loose-object pile in `.git/objects` (biggest distinct-path source).** It stands at 503k files and grows on every machine.
   - The replica should not materialize a replicated loose object that a local pack already holds.
   - It should drain `prune-packable` objects at a bounded rate (for example at most 2,000 unlinks per minute, so the 196,608-entry event table never fills), only for objects in the fleet's kept pack.
   - Owner: replica git (lanes RJ/PL). An unbounded `git prune-packed` would itself be the 460k-path burst that overflows fseventsd.
2. **Code seals rewrite whole closures.** Each new digest is about 3,500 new distinct paths plus as many deletes. Make the snapshot content-addressed (`objects/<sha256>` plus a manifest per digest) and materialize `files/` only when the boot loop actually needs a snapshot.
3. **Capacity gate ledger lock** (about 35 events/s; every waiter takes the directory lock on each poll). Let waiters read the queue without the lock, and use a stable temp name per writer.
4. **Random temp names for 1 Hz state files** (sidecars, beat, warden state). Use one stable temp name per writer and file, written under an in-process chain: the same atomicity with no new distinct path per write.
5. **Root-stream amplification**: git fsmonitor and GitKraken watch the worktree root, so all `.cache` churn reaches them. Declare `SEMIO_MACHINE_STATE_DIRECTORY` (the existing machine-state relocation; default `~/Library/Caches/semio/state`) on every fleet machine, so `.cache` leaves the worktree. Operational rollout per machine (detach images, move, re-attach).
6. **Administrator opt-in (not done, needs the user):** a sudoers rule for exactly `/usr/bin/killall fseventsd` (and the Spotlight daemons) lets the warden's existing runaway restart (`🩻️system-daemons`, 4 GB threshold, 1 h cooldown) act without a person. With the fix in section 5, the replica and git recover by themselves afterwards.

## Proof table (g1-server, fseventsd pid 71404, `top -stats mem,cmprs`, every 30 s, 117 samples)

| time | footprint | compressed | swap used |
|---|---|---|---|
| 22:49:19 | 3,936 KB | 1,136 KB | 4,962 MB |
| 22:59:36 | 3,920 KB | 1,072 KB | 4,946 MB |
| 23:09:56 | 4,304 KB | 1,152 KB | 4,930 MB |
| 23:20:19 | 4,064 KB | 1,072 KB | 4,930 MB |
| 23:30:43 | 4,224 KB | 1,024 KB | 4,922 MB |
| 23:41:01 | 4,496 KB | 1,856 KB | 4,922 MB |
| 23:49:52 | 4,496 KB | 1,136 KB | 4,594 MB |

Range over the hour: footprint 3.9 to 4.7 MB, compressed 1.0 to 1.9 MB, the same pid throughout. This is flat under the normal fleet workload: about 2,000 FSEvents/s routed, 220/s logged, cargo and test lanes running, and the replica daemon resubscribing per generation. No episodic trigger (event-table overflow, mdsync history replay) happened in the window.
