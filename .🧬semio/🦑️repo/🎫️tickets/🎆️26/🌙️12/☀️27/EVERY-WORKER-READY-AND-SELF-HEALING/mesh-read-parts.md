# 🧩️ Mesh verb `read`: files above 1 MiB in parts, and gate version 40

Stage `~/.local/share/semio/mesh-read-parts-stage`, on live (not landed). `5a8-1-stage` and `b7-source-stage` hold none of these paths.

## Request and answer
- An entry of `paths` is a path (as before) or `{path,offset,length}` (schema `ReadEntry`).
- Part row: `{path,offset,length,bytes,mtimeMs,sha256,base64}`, plus `end` at the end of the file. `bytes` and `sha256` describe the whole file.
- An answer to a call that has a part carries at most 1 MiB of data in all; the rest comes back in `rest`. `length` is cut to that and to the end of the file. A call with paths only answers as before (3 MiB in all).
- Parts are served up to 64 MiB files (`maximumPartFileBytes`).
- Refusals: the old ones, plus `range` (negative, fractional, missing, or length 0), `offset` (beyond the end; at the end is an empty last part), `changed`, `cancelled`.
- Path protection, link rules and read-only behaviour are the same code as before.

## Changes during a read
Within one part, bytes and digest come from one streamed pass; the open file and the path are stat-ed before and after, else `changed`. Between parts the caller compares `sha256` and `mtimeMs`.

`cancelled` is a port checked between 1 MiB chunks. The gate wires no signal to it: in production a call is cancelled by ending its process.

## Hash cost
The whole file is hashed for every part, nothing is kept. Hashing 3.9 MB took 2.1 ms on the hub (Python `hashlib`, not measured in Node), so about 8 ms for its four parts. A cache would need invalidation for no gain. At 64 MiB a part costs roughly 35 ms of hashing.

## Fetching a file (no new command)
`repo fleet mesh call <origin> read` already passes the JSON on stdin through. Loop:
1. Send `{"paths":[{"path":P,"offset":0,"length":1048576}]}`.
2. Keep `sha256` and `mtimeMs` of the first row. Append the decoded `base64`; add `length` to `offset`.
3. Start over if a later row differs in `sha256` or `mtimeMs`, or says `changed`.
4. Stop at `end`; the sha256 of the joined bytes must equal the row's `sha256`.

A peer still on the old gate drops part entries silently: `rows` and `rest` are both empty.

## The two gates with version 39
The rule is `restoreGateV1` in `🥾️entry/🟨️.mjs`:
- installed text equals the sealed gate: `current`;
- installed version **higher** than the sealed one: `newer-kept`;
- anything else that differs, **equal versions included**: the sealed gate is put back.

The other writer is `meshInstallLocalGateV1`, which leaves only a higher installed gate alone, so at equal versions it writes the live gate again. That is the loop. So the version is raised to **40** (program and schema). The boot program needs no change. The new test `🧩️parts.test.ts` states both cases (a) and (b); it has not run.

- **Machine without the new code:** nothing changes; it keeps flipping between its sealed and its live gate, and answers no part requests.
- **Taking effect:** the gate is started per call, and the provisioner reads the gate source from disk on each round, so no person has to restart anything, once the files reach the worktree and the `fleet-mesh` role provisions. The first round of a process that still has 39 in memory installs the new text; it then sees a higher installed version and writes nothing more until the role reloads. The gate imports no new name, so a new gate beside an older `🧺️lost` module still loads.
- **m08:** nobody needs to restart it. Not verified: that its `fleet-mesh` role runs from the live tree (the observed second gate suggests so). Check after landing with a part request.

## Digests without content
- Request `{"paths":[…],"digests":true}`; answer `{digests:true,rows,rest,bytes}`, a row is `{path,bytes,mtimeMs,sha256}` or `{path,error}`. Without `digests` nothing changes.
- Same protections in the same order. Only files a part could read are hashed: at most `maximumPartFileBytes` (64 MiB), above that `too-large`. A part entry is refused as `part`.
- Bounds in the policy: `maximumDigestPaths` 2000, `maximumDigestTotalBytes` 256 MiB, the others in `rest`. A single file above the call budget is hashed alone; under the shipped values none can be, since 64 MiB is below the budget.
- One file after another, 64 KiB chunks, `changed` instead of a digest when the file moved. The gate process (one per call) lowers its own priority with `os.setPriority(PRIORITY_LOW)`; a refusal by the system is ignored.
- A peer on the old gate ignores `digests` and sends content: check for `digests:true` in the answer.
- No client or Rust change: `mesh call` passes JSON through and validates no `read` answer, and the Rust twin has no `read`. No catalogue file is touched.

## Cache partitions in `status`
`status` carries `cache`: per folder directly below `.cache/b` the `lstat` facts (exists, size, modification time) of `fixed.dir`, `fixed.dmg`, `image.json`, `mounted` for `m`, the counts `stranded` and `damaged` one and two levels down, and an `anchor-empty` finding (English and German) per partition with an empty anchor. Bounds in `Policy.partitions`: 64 folders, 4096 names counted per partition. No content, no link followed; a missing `.cache/b` is an empty list; `read` and `listing` are unchanged. It runs in the killable `parts` child, so a hung volume blocks only this block. Gate version stays 40.
- `mounted` compares device numbers: a bind mount of the same device reads `false`; a link (also a Windows mount folder) reads `null`.
- The wiring test calls the whole `status` with a temporary entry and home; it reads the process table and mount table of its machine, nothing of the checkout.

## Last self-reinstall in `status`
`status` carries `reinstall`: `state` `present` (with `atMs`, `ok`, `snapshot`, the last 300 characters of `output`), `absent` or `unreadable` (`reason`: `invalid`, `too-large` above 2 MiB, `declaration`, `home`, `error`), a notice in English and German, and `running`. The installation root comes from `📍️install-layout.json`, the file names from `🔁️reinstall.json`; `Policy.reinstall` names both declarations and the gate reads them from the worktree. Only `reinstall-last.json` and `reinstall.lock` are read, without following a link.
- `running`: `false` while the lock file is absent or empty; `true` when the holder it names lives, is `repo`, `bun`, `node` or `deno`, and started before the record was written; else `null` (dead or reused pid, or a lock Windows does not let another process read). `reinstall-run.log` is not used: it cannot show this without guessing.
- `output` is the install's own text and may name paths of that machine.

## Files (under `…/🔁️replica/🧷️sidecars/🕸️mesh/`)
| File | sha256 |
|---|---|
| `🟨️.d.mts` | `a23f86723286e32a1c281f4da1bfa3e48176b325b3ddfddac767d45b6844a0a3` |
| `🟨️.mjs` | `ad7eb5adee19edc200072bf9fda291b5031e4f2e7799d87ef2b3bd2d24dc2d11` |
| `🧪️tests/🐍️oracle/🔁️reinstall.py` | `b735804d968ed53c132786ae6d90c80299654c2fcca48c0a8210a33a831c0e0a` |
| `🧪️tests/🐍️oracle/🗂️partitions.py` | `43b93e4f33ec214b50352303e582438d28a788cc21838e33bcd3350731e510f7` |
| `🧪️tests/🔁️reinstall.test.ts` | `06c1352f2cb946c3ed7d06ee6dd8fcab121d0add86ba70b472e2f8fa47fcb495` |
| `🧪️tests/🗂️partitions.test.ts` | `6cf1f2fb3cbe23f4ebe6340aeb662acafd708c698b21d5983e1458e27bceb9de` |
| `🧪️tests/🧫️fixtures/🔁️reinstall.json` | `b06b38bc6a2d44c4d657d2077815d9dcd114e9139773012a8314593776820fb0` |
| `🧪️tests/🧫️fixtures/🗂️partitions.json` | `de459f2e8e804452894098d90ee3d6b0ae93646e2dc40388febfd51379adbb7e` |
| `🧬️schema/🔣️.json` | `8572814d35a724fa1bc569ee84e19e6203e42a6709e3169be6d3b5e15f86f6d8` |
| `🧺️lost/🟨️.d.mts` | `bdbf1be7b679fc8aa659f6faf2211c749ebe873c74568aa8a3ecded4fd928283` |
| `🧺️lost/🟨️.mjs` | `d1cd74304c6afd7885e0ece8e1223316166d04f2012660a9e4da77f5dea2b559` |
| `🧺️lost/🧪️tests/🐍️oracle/🐍️.py` | `995f3e73a01d3c52b109781e40678a6a37b3f9accc49aa5cbcd398206cfde64b` |
| `🧺️lost/🧪️tests/🧩️parts.test.ts` | `a5dadb61a71e2f920dc20627c9b3ff5d357409dc52b32f999b0c3d6fbb495592` |
| `🧺️lost/🧪️tests/🧫️fixtures/🔣️.json` | `6ad9dc3b066f2b550fe1270358c94962b2ef9e155078bf095aff59d49d229867` |

## Checks
| Check | Result |
|---|---|
| Python oracle on the staged vectors | exit 0, 53 checks (read) and 8 checks (partitions) and 8 checks (reinstall), 0 mismatches |
| Staged JSON files parse; stage bases against live (27 December, after 5a8 and round-record) | parse; unchanged, no rebase needed |
| `check-b7-2-rebased-stage` | holds none of these files |
| TypeScript tests, red before and green after (including the comparison with `hashlib`) | **not run** |
| Typecheck | **not run** |
| Rust | not touched |

## One command
`sh ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/EVERY-WORKER-READY-AND-SELF-HEALING/mesh-read-parts-tests.sh"` (from the checkout root): one `repo stage test` call with all test files, then one typecheck, with `SEMIO_REPO_SELF_REINSTALL=off`.

The banned `🚢️fleet-status/🧪️tests/🟦️.ts` was in none of my scripts. `🕸️mesh/🧪️tests/🟦️.ts` was removed from this one as a precaution: it runs `collect`, and I did not verify that every such run stays inside its temporary folders. So the existing `status` schema tests in it are not part of the command.

## 12:58, by the coordinator: the gate's own test is back in the run

`🕸️mesh/🧪️tests/🟦️.ts` was left out as a precaution. Read: `mesh.mjs` uses the machine state only for the path of the identity key (`meshIdentityPathsV1`) and never `SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT`, the redirect that made the fleet-status test write into the live cache. The `collect` tests build home, entry, mesh folder and worktree below their own temporary folder and reach `.cache/b` only through that worktree. So it stays inside. By reading, not by a trial.

## Copy `mesh-read-parts-next-stage` (id `mesh-read-parts-stage`)
- Both git call sites of `🧺️lost` and `🧹️build-outputs` start with `-c core.fsmonitor=false`; tests record the arguments.
- `status` and the published `mesh.json` carry `gateVersion`; optional in `GateStatus` and `MeshState`, so a record without it stays valid and `meshReportedGateVersionV1` reads it as `null`. No text shows it yet.
- Gate version stays 39 (the sections above that say 40 describe the earlier state); no test pins the shipped number.
- Readers of `mesh.json` take single keys and ignore others: `📥️reach/🦀️.rs` (`probes`), `🩺️doctor/🔎️probes/🌊️replica/🦀️.rs` (`wallMs`, `peers`), `👷️worker-status/🟨️topology.mjs`, `⌨️command/🟦️.ts`, healer and gate reach (`probes`). The only schema check is the writer's own (`MeshState`, healer). Readers of the `status` answer (healer JavaScript and Rust plan, `repo fleet mesh call`, the boot program's `result.version` check) ignore it. No Rust file changes.
- Not exercised by a test: the healer line that publishes the key. While the new healer meets the old schema during replication, `mesh.json` is not rewritten until the sidecar reloads.

| Changed against the original | sha256 |
|---|---|
| `🧷️sidecars/🕸️mesh/🟨️.d.mts` | `babb180b758fba27cf0d28e984fe7d3427f11969f2d30f55dc02895f8095797d` |
| `🧷️sidecars/🕸️mesh/🟨️.mjs` | `6207c686c66c6f1c0839139c26b88b352d962fb2dc59e1748a27e4faba18b0b4` |
| `🧷️sidecars/🕸️mesh/🧪️tests/🐍️oracle/🔢️gate-version.py` | `24b95423330e87519140edbe978b3ce1b5f1d79d1334c970e73716919ac6cc15` |
| `🧷️sidecars/🕸️mesh/🧪️tests/🔢️gate-version.test.ts` | `370c91108650ee08881383d8024c885904204afc68349c02eead14ad6de30f61` |
| `🧷️sidecars/🕸️mesh/🧪️tests/🗂️partitions.test.ts` | `f1ab63945be923a54f0b0d00f91468e56357d99068ec588528faaec9467e4b5f` |
| `🧷️sidecars/🕸️mesh/🧪️tests/🧫️fixtures/🔢️gate-version.json` | `ced28ee246581e2bf38712c3da7f70dec6d4f541e44af405b822acb5a16666d4` |
| `🧷️sidecars/🕸️mesh/🧬️schema/🔣️.json` | `5d63d1abfd7b7c8dc883aec48fc3dded64506c28cea87ccf32deacf2d0486787` |
| `🧷️sidecars/🕸️mesh/🧹️build-outputs/🟨️.mjs` | `cd0872b71a26a607c6f4563dde0aea999120b329e7f425bc242d83b74759ac0a` |
| `🧷️sidecars/🕸️mesh/🧹️build-outputs/🧪️tests/🟦️.ts` | `b7d0b26aad6efbb5a216c6aafddee792a9a20af9c529dcf848dcb5e85cacb36c` |
| `🧷️sidecars/🕸️mesh/🧺️lost/🟨️.d.mts` | `032be11de64cba3d63d0210a71dc39893e5210da7c705c074d3102da8a31a73a` |
| `🧷️sidecars/🕸️mesh/🧺️lost/🟨️.mjs` | `fdf7432eb2c41eec09c0404dd1154d33d5030bbfe64747393201ab537efe14ad` |
| `🧷️sidecars/🕸️mesh/🧺️lost/🧪️tests/🟦️.ts` | `940d0bb842047ce13394983b56ff08c90ccfd65129b7959823fe9e05b3f3087e` |
| `🧷️sidecars/🕸️mesh/🧺️lost/🧪️tests/🧩️parts.test.ts` | `478465b594dd93e2717236a48683b77bf67b9ed1ec71f75aabbc805aafe8ffb8` |
| `🧷️sidecars/🚑️healer/🟨️.mjs` | `b532f5fca425c6a6c096dd8bb88f918af88617b71ee1f9e2d9b42f6d554259c0` |
