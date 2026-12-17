# Typecheck analysis (CRT, read-only, 2026-12-15)

## 1. Where "typescript 1.0.0" comes from: not found on disk, evidence

- Every installed typescript is 5.9.3: root `node_modules` (symlink to `.cache/b/d/m/j/82816453106c24a5663a/node_modules`, relinked Dec 8) and all six images under `.cache/b/d/m/j/*`. No `node_modules/typescript` exists under the repo outside `.cache`, none under `~/.local/share/semio` or the implementation cache.
- Declared: root `package.json` ^5.9.3, `bun.lock` ^5.9.3, two bootstrap packages pin exactly 5.9.3. No package.json declares 1.0.0. The registry is not involved (nothing fetched in these runs).
- The message is `SEMIO_INSTALLED_DRIFT`, thrown by the sealed front-door start loader in `build/📥️source/🔏️closure/🍞️bun/🟦️.ts` (`installedResolve`): it resolves `typescript` from the importer, takes the directory after the LAST `/node_modules/` in the resolved path, reads that `package.json` and compares `installed:typescript@5.9.3` with the version found. "1.0.0" is therefore read from some package.json that sits in a `node_modules/typescript/` directory next to the importer at start time, not from the registry.
- Occurrences: runs `20261214T024939397Z-36935-fh009j` and `20261215T171547176Z-24114-j20c5s` (27 s, exit 75, "front door did not start"). Both lie inside a promotion window. Both are gone now: a later start does not reproduce it.
- Only 1.0.0 writers in the tree: test fixtures in `build/🏛️sealed/🧪️tests/🌱️self-heal` (package `semio-absent-package`, in a temp directory, not typescript). So the candidate left is a transient `node_modules/typescript` stub in a directory above a snapshot copy during promotion (the snapshot copy has 202k files and takes 90 s), or a dangling image link: two bootstrap `node_modules` links (`📦️parsers`, `🛠️tools`) point at `.../82816453106c24a5663a/w/129` and `w/128`, which do not exist.
- Status: cause NOT proven. Missing diagnostic: the drift refusal prints only `typescript@5.9.3 -> 1.0.0` and not the resolved path.

## 2. Why planning a 2 to 4 file typecheck takes over 600 s

- Log of the planning run: "asking the fleet for an idle worker", "reading imports of 2 files", then the 600 s budget. The budget counts wall time while the command waits on the shared promotion resource (4,266 live changes not promoted, snapshot copy of 202,278 files in 89.7 s, repeated per promotion), not CPU work of the import closure.
- Host load 60 to 160 during the cargo leaf pass starves the Bun readers that scan the closure. The closure of two test-rust files is small (library `🦀️test-rust` plus the command and schema); it is not the size.
- So: promotion waits and load, counted as "active work".

## 3. Fix plan

1. Print the resolved path and directory in `installed-drift` (en/de) so the next occurrence names the culprit. Test-first with a fixture that places a stub `typescript` above the importer.
2. Do not count time blocked on `promotion-in-flight` or resource waits toward the 600 s planning budget; report waiting separately (`waiting 412 s, active 38 s`).
3. Run the closure reader below the cargo admission class so a leaf pass cannot starve it.
4. Repair the two dangling bootstrap `node_modules` links via `repo dependencies ensure` (owner: dependencies lane; I did not touch them).

## 4. Reliability after flight 88

Expected reliable once promotions stop (no live changes in flight, cargo runs paused). Not guaranteed while a leaf pass runs. I have no fresh passing typecheck of my two files yet.
