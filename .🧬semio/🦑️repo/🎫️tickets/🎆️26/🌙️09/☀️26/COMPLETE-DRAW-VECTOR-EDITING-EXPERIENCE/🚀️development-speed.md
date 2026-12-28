# 🚀️ How to make development faster for good

Written on 2026-12-23 from what the draw browser build cost on that day. Each proposal names the observation behind it. Nothing here is decided or built unless it says so.

## 🧾️ What cost the time

| Observation on 23 December | Cost |
| --- | --- |
| The draw component was first built without an error at 14:39 (guest-29, the 29th numbered run); most of the earlier runs stopped on half-arrived framework changes, manifests, size budgets, memory or storage, not on draw code | about 14 hours |
| A framework change arrived in parts: callers without the function, manifests without the dependency (guest-13, 14, 15, 17, 21, 24 host rounds, 28, 31, 32) | 10 to 50 minutes each |
| The playground builds the component again although `components describe` has just built the same source | 40 to 60 minutes per start |
| Live tooling judges a sealed cut: `APP_CHANNEL_VERSION` 26 → 27 during a build voided a finished component | about 4 hours |
| Compiler image of fixed size, 30 minutes of lane hold, forecast without credit for units already present (guest-19, playground 17:01 and 17:29) | about 1.5 hours |
| Settings file lost seven keys, forecast became `NaN`, units compiled one at a time | about 1 hour |
| Memory estimate counted 93,818 instead of 1,232 lines for one crate | one risky stop, found in time |
| The replica on g1-m10 has sent nothing since 03:35 and said nothing about it | 16 hours of edits on one machine only, old versions washing back |
| Our own mistakes: missing dependency after a split, two additions that later collided with the author's version, a size check nobody ran | about 2 hours |

## 1️⃣ Changes arrive whole or not at all

The largest single cost. The replica moves files, but a change is a set of files.

- An edit session publishes a **change set** (files, base hashes, a short name). Peers apply it as a whole or keep it aside visibly.
- The sender's gate is small and fast: mounted files exist, every crate name is declared, names defined once, exported names exist, size budgets. `before-cut.py` in this ticket does most of that for 1,042 crates in 45 seconds and is the model.
- A replica that cannot send says so at once, in status and on every dashboard, with the reason and the number of waiting files (blocker filed on 2026-12-23, see `🔁️outgoing-stopped.md`).

## 2️⃣ One known-good base for everybody

- One machine builds the framework continuously and marks the newest state that compiled for host and wasm: **last green**.
- App work cuts from last green plus its own files, not from whatever the live tree holds at that second.
- Contract versions (`APP_CHANNEL_VERSION`, `CHANNEL_VERSION`) have one declaration instead of four, generated for the other languages, and are bumped only together with last green.

## 3️⃣ A sealed cut is judged by its own rules

- Component preparation runs from the cut's own code, as serving already does. Plan with ten places: `🔒️plan-cut-contract.md`.
- `components describe` refuses at the start if the cut's contract version differs from the tree it writes to.

## 4️⃣ One build, many uses

- The playground takes a finished component by the digest of its source, for every plugin, not only for bim and the wfc variants. `⏩️plan-fast-playground.md` says what is missing for draw.
- One pass writes descriptor and component, so that describe and playground are not two builds.
- Host-only changes are served against the published component; that already works with `--serve-existing` after one good run.

## 5️⃣ Smaller recompiles

- Low crates that change often (channel, kernel history, store core) are split into a stable contract and a changing implementation, so that a change does not rebuild several hundred crates.
- The describe emitter depends on contracts only; it cost up to 25 minutes per framework change.
- A fast lane for draw: domain crates, geometry and scene with their tests, without the plugin framework, in minutes on the host.

## 6️⃣ Build infrastructure that explains itself

- Storage: the image grows, or the forecast credits what the lane holds (witness since 23 December, gaps in blocker g1-m10-808).
- Every refusal names the missing amount, who holds it, and the time at which a retry makes sense.
- Schemas are checked when they are read: a missing key is refused by name, never computed as `NaN` (done for the growth policy on 2026-12-23, see blocker g1-m10-819).
- Long builds survive a transient lock fault (done for `SQLITE_IOERR_LOCK`, blocker g1-m10-801).

- Small units compile where they are: at 22:30 a unit of 0.5 to 5 seconds took 20 to 40 seconds on the fleet, because about 100 MB of inputs are shipped for each, while this Mac was idle. Offload by expected compile time against transfer time, not by free slots.
- The progress line counts units that the fleet compiled; at 22:30 it showed no progress for minutes although 157 units had come back.

## 7️⃣ Machines by role

- The Mac with 16 GB steers and shows; heavy passes run on a machine with at least 64 GB. On that day memory, not agents, was the limit: more agents would have made it slower.
- A machine that serves somebody's interactive build does not take fleet work at the same time.

## 8️⃣ How agents work

- Native check of all crates first, guest build only when it is clean: one native round found what several guest runs would have found one by one.
- An addition to somebody else's half-finished change is announced, listed and compared with the author before every cut (`compare-own-edits.py`, `own-edits.txt`).
- A running app from the first day of a feature. Many draw features were written before the app had ever started in a browser; every one of them is unproven until then.
- One coordinator, few agents with clear areas, and a queue of work that needs no compiler for waiting times.

## 🥇 Order

1. Change sets and a replica that reports when it does not send (1).
2. Last green (2).
3. Finished components for the playground and cuts judged by their own code (3, 4).
4. A larger build machine (7).
5. Splitting the hot low crates (5).

The first two address the most frequent stops of the day, the third the longest single losses.

## 🌙 Night of 24 December: what six stopped playground starts added

Draw itself compiled for wasm at 00:37 (guest-35, 425 units compiled, 859 reused, no error). Every start of the page before and after it stopped on something else:

| Stop | Cause | What would have shown it before the build |
| --- | --- | --- |
| 23:46 | image 7 MB short at the component gate | forecast at the start of the run, not after 20 minutes |
| 23:51 | draw withheld from the catalogue: descriptor channel 26, host 27 | the start command refuses at once when its own variant is withheld |
| 00:56 | live hub graph with half an IFC change, although a sealed cut was served | cargo preparation runs in the cut |
| 01:12 | `semio-framework-surface-paint` over 4,000 lines | the size gate at the sender; every react playground of the fleet was blocked |
| 02:24 | one file of that crate older in the prepared base than in the checked tree | one state is compiled and served, never a mixture |
| 02:46 | `semio-ui-retained-tree-tree` over 4,000 lines, then three functions defined nowhere (node graph) | the same gate over all three browser engines |

Also: a `temporary` sync pause was lifted by another machine's healer after 120 minutes (00:24:29) and overwrote unpublished edits here for eight minutes. A pause that protects unpublished work must be `deliberate`, and the replica must never replace content that no journal holds (written, in test).

### New, already in this ticket

- `before-cut.py` now also finds crates used but not declared, functions defined nowhere (nested modules included), and size limits of all three browser engines. It answers in one to three minutes; it found the missing world functions that a build shows after half an hour.
- Root cause of half-arrived changes on slow machines: the replica uploads file by file but announces only at the end of a pass (g1-m07: 221 s per turn, killed twice). Announcing in small batches and holding incomplete sets back at the receiver are written and compile, tests not finished: 250 passed, 3 failed in the engine package.

### Added proposals

1. **Sender's gate**: the checks of `before-cut.py` run before a change set is published, on every machine. This removes most stops of both days.
2. **A size limit warns at 85 % and names an owner**; at 100 % the change that crosses it is refused, not the next person's build.
3. **`dev playground` has a dry run** that checks in under two minutes everything it will refuse later: variant listed, graph resolvable, sizes, storage, memory, contract version.
4. **Last green for the browser engines**: prebuilt surface, editor and node graph by source digest for the whole fleet. An app developer should never compile them.
5. **One page per app that is always running** on a strong machine from last green, so that a feature is seen on the day it is written.

## Stale draw test targets (24 Dec)

- Cause: type changes (PagedRaster replacing RasterImage) were checked with `check --lib` only; nobody compiles the test targets after a type change, so `cargo test` stopped at the first stale file and no draw test could run.
- Proposal: a nightly `repo cargo -- check --tests --keep-going` over the draw, plugin and store workspaces on the fleet, with its errors as blockers.
