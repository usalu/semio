# 🕸️ mesh-41: what the joined stage carries

> **27 December, 23:20: `mesh-41-stage` as it is now is BROKEN and must not land.** `meshCollectV1` lost its `return` line when the parts were joined; no test saw it (the only one that calls the whole function is the mesh's main test, which was not run on the joined text). It is joined again after `mesh-read-parts-stage` is frozen. Then: (1) compare every function of the joined text with its parts, (2) the mesh's main test green on the joined text, (3) take in `mesh-unknown-folders-stay-stage` (it already has the line; check that it is not there twice), (4) the test of the installed form calls every exported function once with stand-ins, so that a lost `return` is seen without the main test (main session's rule).

- **Three test cases must not stay forgotten:** the `hdiutil` image case, the gate verb `collect` and the real `sshd` end-to-end case are skipped in live's mesh tests and come back with ports of their own in `mesh-test-guard-stage`. None has been run.

## `mesh-41-stage`

Lowest first: `mesh-read-parts-next-stage`, `reclaim-request-type-stage`, `mesh-test-gate-restore-stage`, `emergency-ends-fleet-jobs-only-stage`, the mesh part of `retained-births-stage`, `sweep-keeps-content-stage`, `mesh-test-guard-stage`, `mesh-installed-form-stage`, version 41 with the field `installer` in `MeshState` and the test `🔢️gate-text`. Those single stages must not land on their own as well. Before it: `healer-check-before-replace-stage`, `entry-guard-stage` (start program 59), and the daemons restarted so that the healers run the check (`installer` in their `mesh.json` says since when). Lands only after the user's yes.

## For the joining (from worker-readiness, 28 December)

- `🕸️mesh/🟨️.d.mts` on live does not declare `meshHealDependencyLinkV1`, `meshPlacedImagesV1`, `meshReleaseImageV1`, `meshRemoveImageRemnantsV1` and `meshRemoveUnrecoverableImagesV1`; `meshRetireImagesV1` is declared with another number of arguments. The joined 41 declares every exported function, so that the type check of the joined text can fail on a lost one.
- `mesh-read-parts-stage`: fast type check without a new error (34 old ones of live). It is frozen after its full tests.
- The notice for unknown folders needs its display (`👷️worker-status/💽️storage/🟨️.mjs`, apps); 41 is not finished without it.
- **No field `installer` in `MeshState` any more** (28 December): the healer states its check in `<store>/v1/origins/<origin>/installer.json` (schema `Installer` of the healer, with the hash of its program). Leave the field out when joining; `rollout-59-and-41.md` part "Status" speaks of the old place.

## Decided 04:05: the rule `setup` leaves mesh 41 altogether

- By `mesh-unknown-folders-stay-stage` such a folder is only removed when it carries the marker `.semio-provisioning.json`. No program of ours writes this marker, and none writes the folder: it was made by hand, once, on g1-m02. So the rule could never act again; dead text that deletes is worse than none.
- What it would have deleted there: `~/semio-g1-m02-setup`, 10.73 GB in 71 files (02:49:57), four archives with g1-m02's own unpublished edits of 11 December; 125 of 150 critical paths named in the ticket were never sent again. Possibly the only copy (worker-readiness).
- So when 41 is joined anew: take out the rule `setup` (policy, schema, texts `mesh.emergency-setup-*`, code in `🧽️reclaim`, its tests and the marker), instead of the marker solution. The folder then counts as unknown: shown, never removed. The row kind `setup` leaves the enum too.

## Ready to join (04:25)

- `mesh-read-parts-stage` FROZEN: 23 files, checksum over all `0627ac4f7a816c17`; its tests ended 04:18 with exit 0. `reclaim-request-type-stage` frozen: 1 file, `77fed5dc25b1d5fc`. Check before and after joining: `freeze.py <stage> check` in worker-readiness's ticket folder.
- **The rule `lost` (rounds the replica set aside) is safe on live already** (read 04:35): the emergency clean-up removes a round older than 2 days only if its content is proven to be published (`lostProof`: its `sha256` stands in a `put` event of a journal in the store, never because of a blob alone); unproven, unreadable or out of time = kept. So g1-m03's 704 texts that exist nowhere else are not removed by it. Nothing to add in 41; only make sure while joining that this proof and its tests stay.
- The five red tests of `🚨️emergency/🧪️tests` on live (mounted volumes): decide while joining, live's behaviour (keep) is the careful one, so adapt the tests, with the reason.

## Joined 28 December (by lean-builds; `mesh-41-stage`, 75 files, 30 new)

Built anew from live's text of 28 December, layer by layer (each stage's own change from its base to its tree merged onto the text so far), after `healer-check-before-replace-stage` and `entry-guard-stage`. The broken stage lies aside as `~/.local/share/semio/mesh-41-broken-1227-aside` (do not land it). `mesh-unknown-folders-stay-stage` is contained and must not land on its own.

### Proof by program
Every top-level declaration, test and JSON value that a stage changed against its base, compared with the joined text (bodies, not names). "word for word": the joined declaration equals the stage's. "merged, all pieces present": another stage changed it too, and every inserted piece is in the joined one.

| Stage | files | added | changed | removed | word for word | merged, all pieces present | new exports | JSON values | JSON removed | listed below |
|---|---|---|---|---|---|---|---|---|---|---|
| `mesh-read-parts-stage` | 23 | 65 | 16 | 0 | 80 | 1 | 12 | 109 | 0 | 0 |
| `reclaim-request-type-stage` | 1 | 0 | 1 | 0 | 1 | 0 | 0 | 0 | 0 | 0 |
| `mesh-test-gate-restore-stage` | 1 | 0 | 1 | 0 | 1 | 0 | 0 | 0 | 0 | 0 |
| `emergency-ends-fleet-jobs-only-stage` | 5 | 4 | 9 | 14 | 11 | 2 | 0 | 2 | 11 | 0 |
| `retained-births-stage` | 8 | 26 | 7 | 1 | 29 | 3 | 8 | 114 | 0 | 1 |
| `sweep-keeps-content-stage` | 9 | 21 | 6 | 0 | 22 | 2 | 5 | 53 | 0 | 3 |
| `mesh-test-guard-stage` | 16 | 42 | 20 | 0 | 59 | 3 | 20 | 0 | 0 | 0 |
| `mesh-installed-form-stage` | 1 | 4 | 0 | 0 | 4 | 0 | 0 | 0 | 0 | 0 |
| `mesh-unknown-folders-stay-stage` | 20 | 67 | 26 | 9 | 84 | 0 | 22 | 126 | 16 | 19 |
| **sum** | 84 | 229 | 86 | 24 | 291 | 11 | 67 | 404 | 27 | 23 |

The 23 listed points, all looked at: 4 are declarations where the joined text holds more than the stage (`meshCollectRetainedBirthsV1`, `meshRemoveUnrecoverableImagesV1`, `meshCollectV1`, the `.d.mts` of `meshRemoveImageRemnantsV1`: the removal records of the unknown-folders stage are inside them); 19 are the rule `setup` taken out as decided (policy, texts, `reclaimSetupMarkedV1`, ports, code, tests, fixture, oracle).

Other direction: on live and gone are only declarations a stage removes on purpose, and the test of the rule `setup`. Against the broken 41, apart from what the unknown-folders stage changed, only these differ: the two reclaim functions (`setup`), the healer (its stage now writes `installer.json`), the storage report and the export of `meshImagePortsV1` (display), and the new tests of the installed form.

### What the joining itself changed
- One `return` in `meshCollectV1`, after the refusal check, with `unrecoverable`, `retainedSummary`, `retained` and `unknown`.
- The sweep's own `busy` is `meshFolderUseV1`. `meshGateVersionV1` and `Policy.gateVersion` 41; checksum of the installed files recorded in `🧪️tests/🧫️fixtures/🔢️gate-text.json`. No field `installer` in `MeshState`.
- Rule `setup` removed. The home folder `semio-<origin>-setup` stays named as an unknown folder (`unknownHomeFolder` in the policy), nothing removes it. Lost rule and `lostProof` as on live.
- Declarations added: `meshPlacedImagesV1`, `meshReleaseImageV1`, `meshHealDependencyLinkV1`, the missing arguments of `meshRetireImagesV1` and `meshRemoveImageRemnantsV1`, `meshEnsureLaunchV1`, `gateReaderPathV1`, and `🛡️detach/🟨️.d.mts` (re-exports the source's; 25 names match).
- Display: `readStorageV1` returns `unknown` (read only), schema and declarations; the Storage tab of the macOS app (`Resources.swift`) and the Windows app (`Storage.cs`) shows its notices in both languages; test `💽️storage/🧪️unknown.test.ts`.
- Installed form: every one of the 288 exported functions of the installed copy is called once with stand-ins and keeps a pinned outcome (`📦️calls.json`); and the TypeScript compiler reads that every function declared to return a value returns one on every path. A lost `return` is red by the second test even where the call ends early or throws.
- Emergency tests: the three mounted-volume tests carry the reason (a mounted volume is kept) in a docstring. The critical-floor tests left with `emergency-ends`.

### Checked and not checked
Tests in a scratch mirror, each file after `check-banned.py`, through `bounded.py`: 34 files, 243 pass, 0 fail, no skip (all mesh tests that are not the three below, the healer's replace test, the new storage test). The second run started after the guards of 05:21; no test process was refused.
Not run: `🚨️emergency/🧪️tests`, the main `🧪️tests/🟦️.ts`, `🧹️build-outputs/🧪️tests`, the healer's other tests, the other storage tests, restore-gate, `🚪️gate.ts`. No type check. Neither desktop app built (Swift parsed only, C# not at all). Pinned outcomes of the calls seen on macOS only. Of the 288 calls 105 end by throwing on their stand-in: they only show that the function is there and runs up to that point.

### Type findings of 28 December (37 new; live's 47 old ones untouched)

| Findings | Where it came from | Repair |
|---|---|---|
| 25 `drift.undeclared` of `🛡️detach` | the joining (the new `🛡️detach/🟨️.d.mts`; the drift rule does not follow `export *`) | the 25 names re-exported one by one |
| 4, main test 1023 to 1026 | the joining (`meshReleaseImageV1` declared with `image: string`) | `string \| undefined`, as live's test calls it |
| `meshKillV1` arity, main test 154 | `mesh-test-guard-stage` | rest parameter; type of `peer` |
| `🗑️retained` 52 and 90 | `retained-births-stage` | type of the expectation; `use` declared on `MeshImagePortsV1` |
| `🧨️unrecoverable` 39 and 40 | `sweep-keeps-content-stage` | the notice of a kept row declares `en` and `de` |
| `🚨️emergency` test 230 | `emergency-ends-fleet-jobs-only-stage` | `fd` on the rows of the stand-in |
| `🛟️restore-gate` 22 | the frozen `mesh-read-parts-stage` (worker-readiness) together with `entry-guard-stage` | **more than a type:** `restoreGateV1` there needs the gate folder; without `directory` it answers `refused` ("no gate folder was given"), so the test's three expectations would be red. The test now passes `directory: mesh`, the folder it already names in the environment. Changed in 41 only; not run (banned). |

After the repairs: retained 7, unrecoverable 28, commands 5, installed form 3, gate text 1, all pass. `taken-back.py`: 0 questions for the two stages before; 3 for `mesh-41-stage`, all test files and all meant: the emergency tests `emergency-ends` removes or rewrites, and the two skip notes that the port cases of `mesh-test-guard` replace (`noRealCommands` stays as often as on live). The type check of the repaired text runs after 09:00.
