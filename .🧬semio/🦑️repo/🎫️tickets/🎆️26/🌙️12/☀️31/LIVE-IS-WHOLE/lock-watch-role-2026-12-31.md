# 🔒️ Server role `lock-watch` (31 December, hub)

Sources of statements: **measured** = run here; **read** = taken from code, files or logs; **inferred** = my conclusion.

## Stage

Two stages count, cut by the coordinating session from `lock-watch-role-stage`: `~/.local/share/semio/lock-watch-code-stage` (17 new files, `after` empty since the gate's reader is live, 15:41) and `lock-watch-starts-with-the-server-stage` (the topology file and the two tests that list the children). `lock-watch-role-stage` is out of date. Changes after the cut are in the code stage only.

Below `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/`:

| Path | Content |
|---|---|
| `🔀️lock-correction/🟦️.ts` | corrects locks with Cargo; knows nothing of the role |
| `🔀️lock-correction/🧪️tests/` | `🟦️.test.ts`, `🐍️.py`, `🧫️fixtures/🔣️.json` |
| `🔒️lock-watch/🟦️.ts` | one round, everything through ports |
| `🔒️lock-watch/🧮️inventory`, `📖️reading`, `👷️worker` | what a change reaches; the gate's reader plus surplus lines; short-lived reading processes |
| `🔒️lock-watch/🗂️index` | the one question to the crates.io index |
| `🔒️lock-watch/🔌️adapters`, `🛰️sidecar` | machine side; the process the supervisor starts |
| `🔒️lock-watch/🔣️.json`, `🧬️schema`, `📖️texts` (en, de), `🧪️tests` | policy, shapes, words, tests |
| `🗺️topology/🔣️.json`, `🗺️topology/🧪️tests/🐍️.py`, `🔁️replica/🧪️tests/🧷️sidecars.ts` | the child `lock-watch` (server only, `onRetired` stop, `outlives` false) and the two tests that list the children |

The module:

```
lockCorrectionV1({root, workspaces, overlay?, homes?, tools?, keep?, signal?, milliseconds?, progress?})
  -> Map<workspace, {verdict: "fits"|"refused"|"unjudged"|"outside", lock, outside, detail}>
```

Cargo starts at the root of the file system with an environment built from nothing and no compiler wrapper, so no config above any folder and no variable of the caller reaches it. `metadata` compiles nothing.

`overlay` is a map of path to text (`null` = deleted) or a stage folder. It runs `cargo metadata --offline` in a folder of links, compares the outside packages, then `--locked`. `metadata` was chosen over `update --workspace` because it changes the old lock least.

## A round

- Every 10 minutes. It reads only the workspaces that reach a changed manifest or lock (path, size, mtime, then sum), everything on the first round and once a day.
- A new misfit is named after two equal readings 60 s apart, once; "fits again" once. Manifests younger than 5 minutes are waited for.
- Corrections Cargo accepts go to one stage, `~/.local/share/semio/lock-watch-locks-stage`. It never lands.
- Below 25 GiB free it stops and says so once. One at a time (`run.lock`, a dead holder does not block). Niceness 10, Cargo included. A round with nothing changed writes no file and no line.
- A workspace no index can judge is named once.

## The one question it asks crates.io

Decided by the coordinating session on 31 December. `lockCorrectionV1` stays offline (`repo stage lock` uses it so).

- Only after the offline try did not judge, and only for locked crates.io packages whose version no local index holds. The names are read from lock entries with a crates.io source; a name that a package of our own carries is left out. No name of ours can leave.
- One `GET https://index.crates.io/<path>` per name; nothing downloaded, nothing run. The answer goes in Cargo's cache form into `.cache/f/lock-watch/fetched`, which joins the union index. Locked versions are kept; a new outside version or package is named as "outside", not taken.
- At most once an hour per package, also over a restart. Without network the workspace stays unjudged and that is said once.
- A new outside dependency that no lock holds yet is never asked for: the workspace is unjudged and Cargo's words name the package.
- Tested with a canned answer that Cargo then reads. **No real request to crates.io has been made.**

## For the landing order: what restarts when the topology file changes

| Program | Effect | Source |
|---|---|---|
| Replica daemon on the hub (native `.../fleet/entry/native/repo replica run`, binary of 21 December) | Not restarted. It reads the sidecar list once at its start, so **`lock-watch` starts only at the daemon's next start**. | read: `🔁️replica/🏃️daemon/🛟️supervise/🦀️.rs` `load_sidecars` |
| Native binary | The topology is compiled in (`include_str!` in `🏃️daemon/🦀️.rs` and `🌊️backlog/⌛️lag`). Whether the hub then builds and installs a new binary by itself: **not known**. | read |
| `build-agent`, `compile-health` (every machine), `build-scheduler`, `build-cache` (hub) | The file is in their code closure, so each restarts for it. | read: walk of their relative imports, via `🗺️topology/📖️reader` |
| `fleet-power`, `fleet-host`, `fleet-mesh` | Not in their closure. | read: same walk |

When they restart, for a file outside their own code (read: `📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🧬️schema/🔣️.json`; that their watcher counts the same closure is inferred):

| Role | Quiet time | At the latest | Note |
|---|---|---|---|
| `build-agent` | 5 min | 30 min | takes no new work and lets running work finish (bound 65 min) |
| `build-scheduler` | 30 min | 2 h | |
| `build-cache`, `compile-health` | 6 h | 24 h | |

How long each is unavailable during its restart: **not known** (not measured). How long replication pauses when the daemon is restarted to start the role: **not known**.

## Measured

| What | Result |
|---|---|
| Tests | 37 pass (Bun), 1 Python reading of the fixtures; the Cargo tests ran with the pinned toolchain |
| First version, everything, load about 88 | 299 workspaces, 939 s, parent 816 MiB (fixed afterwards), workers 254 MiB; 136 misfits (135 brought by `g1-m01`, 1 by `g1-server`); 3 corrections accepted, same bytes as `lockfix.py` |
| Round after 182 locks landed, load about 50 | 185 read and 136 read again, 723 s; 136 "fits again", 0 misfits; parent 138 MiB, worker 272 MiB, largest sum at one sample **341 MiB** (limit asked: 300) |
| Round with nothing changed, check alone, load about 80 | 15 s, 76 MiB, 9,224 `stat`, 1 sum, one `git ls-files`, about 600 existence checks |
| Cancel | SIGTERM to my round: ended in 0.4 s, nothing left. SIGINT by the coordinating session: 8 s with its Cargo child |
| Cargo against `relock` (old locks from `relock-20261231-144326-stage/base`) | 8 of 8 same bytes, 2.5 to 9 s each |

The daily full round looks beside every tracked manifest (about 5,900 existence checks) and visits about 286,000 paths per reading (cached by the system after the first).

### Faults found after the first report

- The final code could not start (`homedir` not imported); 37 green tests did not see it, because none started the real program. One test now runs `round` of the real sidecar file as a process over a made-up tree; it fails without the import.
- That test found that a round crashed when a reading process gave no answer. Such a workspace now counts as unread.
- In the sealed run Cargo picked up the compiler wrapper `repo` from a config above the temp folder. Mended as above, with a test.
- `op` in one test call was a type error.

Full round by the coordinating session with the mended version (its figures): 299 workspaces, 450 s, at most 310 MiB, 0 misfits, in agreement with Cargo's count; the next round 1.5 s and silent.

## Not run

- The role under the real supervisor (nothing was installed or started).
- A round over live with the final code. After the last full round the correction moved into its own module and the index question was added; both are tested on fixtures only. The module has not been run over live, neither plain nor with an overlay (the Cargo calls it makes were: 8 of 8 above).
- Fewer workspaces per worker, to bring the 341 MiB below 300: not tried. The hub was busy with other searches. A worker leaves above 160 MiB (`recycleMiB`); one large workspace alone reached 197 MiB.
- A real request to the crates.io index.
- `🧷️sidecars.ts` and the topology's Python test with the new child (the list was checked against the staged schema only).
- Windows and Linux.

## Open points and next steps

- 9,200 `stat` per quiet round. Next step: take the changed paths from the journals' new entries each round and `stat` once an hour. Not built: it needs stored read positions per journal, which would end the silent round.
- The first round names misfits only after both readings (10 to 20 minutes). Next step: name in portions.
- The build store's Cargo home holds no index now, so only `~/.cargo` and the fetched files are asked. `✏️s/🔌️plugins/🧱️block/🗿️artifacts/◻️2d` was unjudged offline with its old lock (`ahash` 0.8.17 missing).
- `cargo metadata --locked` accepts a lock with a surplus line, so a "surplus" misfit does not by itself break a `--locked` build (measured on the fixtures).
- Locks below `📦️packages` are ignored by git (about 105 nested workspaces, the dashboard's journey driver among them). The role reads them; the daily round finds new ones.
- A workspace whose `Cargo.toml` git does not track is not read.
- A framework manifest reaches about 240 of 299 workspaces; on a busy tree their corrections wait until it is 5 minutes old.
- The reader is unchanged. It parses the manifests again for each workspace; an optional `crates` argument of `gateLockGapsV1` would be the smallest change that lets readings share them.
