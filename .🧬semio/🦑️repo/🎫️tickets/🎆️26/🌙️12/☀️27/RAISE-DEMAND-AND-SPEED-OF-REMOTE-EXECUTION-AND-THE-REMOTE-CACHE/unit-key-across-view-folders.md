# Unit key across view folders, and lookups that get no answer

28 December 2026, about 03:00. By reading, two lookup files of the hub, and trials with a fake compiler. No Cargo.

## 1. A lookup that times out (read)

- **Counted as a miss: yes.** `obtainFleetUnitV1` answers `compile("fault")`; the lookup file records `miss`. It also writes a `remote-skip` event with the reason and counts a fallback `fault`, so it can be told apart there, not in the lookup file.
- **Limit:** 3 s per attempt (`timeouts.lookupMilliseconds`). If the server answered within the last 5 minutes, attempts repeat with back-off for up to 12 s (`rideThroughMilliseconds`), else one attempt.
- **Asked again:** not after the fault. The unit is compiled at home at once.
- **Spreads:** the first timed-out call marks the cache `down`; for 15 s (`breaker.downMilliseconds`) other compiles on that machine skip the lookup (`breaker: down`).
- **Busy answers (429, 503)** become a silent miss.
- With reads of 2 to 5 s and a 3 s limit, this costs builds now.
- Not found: where the word `new` in worker-readiness's figures comes from.

**Proposed repair (not written):**
1. `lookupMilliseconds` 3,000 to 10,000: a wrong miss costs minutes of compile.
2. A timeout on a server that accepts connections does not mark it `down` for others; a transport failure does.
3. The lookup file records `unanswered`, not `miss`.
4. A unit expected to cost over 60 s asks once more before it compiles.
5. No key changes.

## 2. Same source, different key (hub lookup files, 27.13:12 to 28.01:17, 4,449 rows)

Pairs: same crate, slot, lane, source, toolchain and contract; consecutive different keys: **1,257**.

| Differs directly | Pairs |
|---|---|
| `externs` only | 1,241 |
| `externs` and `roots` | 10 |
| other | 6 |

The 1,241, followed down to the lowest dependency that differs:

| Lowest difference | Pairs |
|---|---|
| dependency not in these records | 509 |
| the dependency's source changed | 313 |
| the dependency's kind (check or build) or features differ | 418 |
| same key, other bytes (`semio_framework_replica_engine`) | 1 |

- **No culprit found.** The second-last row is partly my matching: a lookup does not say which build of a dependency was used.
- The records hold no path, so builds from `.cache/w/<id>` cannot be told from checkout builds.

## 3. Folder in the key (tried: real wrapper, fake compiler, small library)

Two view folders and the plain checkout, each with Cargo's `--remap-path-prefix=<root>=.`:

| Case | Keys |
|---|---|
| plain; same dependency bytes; `env!("CARGO_MANIFEST_DIR")` | one |
| build script `OUT_DIR` with `include!`; `OUT_DIR` set but unread | one |
| dep-info with absolute paths; procedural macro | one |
| dependency bytes that contain the folder | split |
| source reads `CARGO_MANIFEST_PATH`, `CARGO_TARGET_TMPDIR` and `CARGO_RUSTC_CURRENT_DIR` | split (tried together; my fake target folder differed too) |

**No repair of the key proposed.** A key that forgets something gives wrong results, and nothing here shows that the folder reaches it in real builds.

## Not checked

The fleet's index itself. The local unit store of a view build is answered below (by reading).

## Which unit store a build from `.cache/w/<id>` uses (by reading, not run)

**The checkout's own store. Not an empty one per session.** Paths below are under `🧰️framework/🛍️products/🦑️repo/🔨️modules`.

| Step | Where |
|---|---|
| `.cache/w/<id>` is only the generated closed workspace Cargo reads: default folder `<checkout>/.cache/w` | `📚️library/🏗️build/🦀️cargo-closure/🔌️invocation/🟦️.ts:127`, policy `directory` in its schema |
| The relay closes it with `root: workspace`, the checkout | `📚️library/🏃️process/🟦️.ts:151` |
| The MCP dev server builds with `repo cargo --store=shared ... build` | `📚️library/🎛️commands/🛠️dev/mcp-identity.ts:41`; `mcp-native-preparation.ts:41` builds with the checkout as `workspace` |
| Native `repo cargo` places the compiler store from the checkout `root`, not from Cargo's folder | `📚️library/🏗️build/⌨️command/🦀️cargo/🛤️session/🦀️.rs:463`, `:660` |
| Unit store = `<compiler store>/u`, workspace root = `root` | same file `:743`, `:745` |
| `SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT` is not set by these builds. It is private to snapshot lanes, and ordinary ingress removes it | `📚️library/🏗️build/⌨️command/🛂️admission/🦀️.rs:40`-`:43` |
| Inside a snapshot lane it names the live checkout, so the lane uses the same store | `📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🏠️short-root.ts:10` |

One other store exists: the MCP release fallback (`💻️client/🔌️mcp/🔨️build/📦️release/🛟️native-fallback/🟦️.ts:40`, `:107`) uses `~/.cache/semio/native-fallback/u`. It is one per machine and kept across source digests, so it is not empty each time either, but it does not share units with the checkout's store.

So an empty local store does not explain tonight's load, and no repair is proposed. Not checked: that the lookups recorded on a worker really lie in one store; `repo cargo` started by hand from inside `.cache/w/<id>`.
