# Green release pipeline on g1-server (2026-12-18)

## Verdict

1. The case refusal is not outside the native fallback by design: the fallback decision is made up front (`compilerPartitionUsableV1` in `📦️release/🟦️.ts`, which asks `repositoryCompilerCaseUsableV1`), and that decision disagreed with the compiler store about one thing, whether a Darwin compiler lane exists. When it answers "usable" and the store then refuses inside the admitted scope, the refusal is recorded as the first failure of the process and closes the process admission (`track`/`admit` in `🏃️process/🟦️.ts`), so the fallback that follows is refused as "Original process admission closed - first failure: ..." - exactly the log text of the failed installs (about 1 760 s in `build:neutral-child`, right after the 188k-file source copy).
2. There is no bun test gate in the install graph. `repo-mcp:install` depends on `repo-mcp:build` only (`📋️project.json`); the build is `buildFrozenRepoReleaseV1` (cut, native cargo build, source digest check, signing, receipt, smoke/self-check, publication). The "First failure (bun test) ..." runs named in the request (`...-gystgn`, `...-uav4wk`) are `repo test-file` runs of peers, not installs. The only gates of the shipped closure are the Rust closure of `semio-framework-repo-cli --bins` (compile), the frozen source digest, the signature/receipt checks and the binary's self-check; none of them runs a test suite, so nothing needed narrowing.
3. Green compatibility was stricter than the binary it vouches for (changes below). The current store has no compatible receipt because `📥️dependencies.json` changed at 06:38 (after the 05:38 release) and the host-capacity ledger contract changed afterwards: that part is a genuine contract change that needs a fresh build.

## 1. Where the case refusal arose

- Throw sites of "Case-sensitive host filesystem required for a directory partition" (`nativeDirectoryProtocolV1().refusals.caseInsensitive`): `requireRepositoryCompilerCaseV1` (`🏗️compiler/🔠️case.ts`, outside any admitted scope), `withRepositoryCompilerStoreOwnedV1` (`🏗️compiler/🟦️.ts` lines 75 and 79, inside the admitted scope: backend is not a directory partition, or the partition anchor is not `sensitive`), and `allocateNativeDirectoryV1` (partition birth).
- In the non-native release path the first compiler store opened is the default lock settler of `captureFrozenRepoReleaseSourceV1` (`withRepositoryCompilerStoreV1(workspace,"release",...)`), which runs after the copy of the source cut; the compile itself is the second.
- The up-front decision used `repositoryAdoptableDarwinCompilerPlacementV1` = lane directory present plus lease rows (`repositoryFundedDarwinCompilerPresentV1`). The store adopts a lane only through `repositoryRegisteredDarwinCompilerPlacementV1` = lane committed (both image receipts and backings plus the child birth receipt) and then present. A lane directory of an interrupted or abandoned birth (the substrate owner was birthing and removing lanes under `.cache/x` and `.cache/compiler/darwin` on 12-18; both are gone since 13:58) is "present" but not "committed": the decision said usable, the store did not adopt the lane, opened the original `rust` partition and refused inside the admitted scope. The fallback was then refused by the closed admission.
- I could not observe the 11:58 state itself (the lane directories were removed at 13:58 and no stack is kept for the failure), so this is the only mismatch I found between decision and store that fits every symptom; today the decision answers false on this host (no lane, `.cache/b/r` is a mounted image, the volume is case-insensitive) and the fallback path is taken.

### Change

`⚓️active.ts` (`🍎️substrate/📍️layout/`): `repositoryAdoptableDarwinCompilerPlacementV1(workspace,quote,committed)` now answers a lane only when it is quoted and committed, the judgement of the single entrance the store uses; the two judgements are injectable seams of the function. Everything that decides before admitted work (`repositoryCompilerLanePresentV1` in `🔠️case.ts`, so `requireRepositoryCompilerCaseV1`, `repositoryCompilerCaseUsableV1`, the cargo preparation check and the release decision) follows. The release decision still re-registers the lease rows of a committed lane before it answers.

Test: `🍎️substrate/📍️layout/🧪️tests/adoptable.{json,test.ts}`: 5 vectors (quoted and committed, committed with retired custody rows, directory only, never born, parent cannot fund) against a SQL oracle (`bun:sqlite`) and the function; 5/5 pass together with `custody.test.ts` (10 pass). `🔨️build/📦️release/🧪️tests/compiler-case.test.ts` 9/9 pass.

Residual risk (not changed, owner area `🏗️compiler/🟦️.ts`): any other refusal of the declared case error inside an admitted scope still cannot be followed by the in-process fallback. Making that refusal a `CallerAnswerV1` (which `track` treats as handled, like `ProductLaneBusyErrorV1`) at the two throw sites and in the partition-action wrapper would remove the class; not done because the compiler store and partition code are under active edit by the control-plane ticket.

## 2. The test gate

Nothing to change: see verdict 2. Evidence: `repo-mcp:install` `dependsOn: ["build"]`, `PublishingInstallScript.run` = `InstallScript.run` then `publishGreenRepoReleaseV1`; no `bun test`, `test-file` or `repo test` call exists in `📥️installation/🟦️.ts`, `🔨️build/📦️release/🟦️.ts`, `🔨️build/🟢️green/🟦️.ts`. `test-install` (the installation tests) is a separate target that nothing in the install depends on. The failing runs in the request:

| run | command |
|---|---|
| 20261218T115811916Z-58374-alixno | `repo run repo-mcp:install` (case refusal) |
| 20261218T123152257Z-41930-gystgn | `repo test-file ...bootstrap/dependencies/storage/tests/progress` |
| 20261218T112939444Z-89538-uav4wk | `repo test-file ...sidecar/ready/tests/crash-record` |

## 3. Green compatibility

- A receipt carries one digest per contract file (`GREEN_CONTRACTS_V1`, five files: cargo request schema, dependencies schema, tools, host-capacity schema, build policy); a generation is compatible when every digest equals the live tree's. The five are exactly the files the binary reads and refuses on (`[stale-binary-contract]`); no unrelated contract file is in the set, so the set was right.
- The comparison was stricter than the binary: the binary admits a checkout when its facts still contain everything it embeds (`compatible_with`, descriptions, titles and messages ignored, additive optional properties allowed) and serves the checkout's policy when it has every key of the compiled one with the same kind (`conforms`, values free). The green digests (a) hashed the full named subtrees of the 44-definition host-capacity ledger including prose, and (b) hashed the `hostCapacity` values, so every prose edit or retuned capacity value made all releases "incompatible".
- Change (`⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/📜️contracts/🟦️.ts`, schema description, Python oracle): `ledger` digests the behavioural facts of each named subtree (prose free); `capacity-policy` digests the shape (keys and kinds, array members free, values free; an added or removed key or a changed kind is still another contract). Vectors: 6 new and 1 changed in `🧪️tests/🔣️.json`, equal to the independent Python oracle (`🐍️.py`); 3/3 pass. Old receipts hash with the old algorithm and simply stay incompatible; they are all older than the contract change anyway. Additive optional properties of a `facts` contract remain incompatible (conservative; the receipts keep digests only, a fact set per receipt would not fit the 16 KB receipt bound).
- Other tests in the green area (`green-generation/🧪️tests/🟦️.ts`, `🔨️build/🟢️green/🧪️tests`) already fail on this tree for reasons unrelated to the digests (selection model vs. verified set, `publishGreenRepoReleaseV1` result shape in `prev-green.test.ts`); not touched.

## 4. Install

See the end of this file for the run outcome.

### Install outcome (until 15:20)

- The machine's own reinstall flight (pid 524, started 14:00) already runs `repo run repo-mcp:install` with the transient retry, so no second install was started (it would only contend for the flight's lock).
- Run `20261218T135621535Z-22412-9vqu0r` (15:00, with the decision fix in the sealed implementation) got past the former failure point: snapshot of 189 720 files captured, the native cargo fallback started ("native compile fallback" path, unit cache chain) and the case refusal did not occur. It then failed on a peer's in-flight edit: `semio-framework-repo-compiler-scheduler` E0433 `cannot find session in crate` at `🏃️process/🪓️termination/🎟️admitted/🐧️unix/🦀️.rs:40` (the `admitted` file is path-included into the scheduler crate by `📦️artifacts/🏗️native-build/🎟️admission/🦀️.rs`; the peer was adding `🪓️termination/🧹️session` at 15:04 and the including crate has no `session` module yet). Not touched.
- Later attempts (`...-y1hlpv`, `...-oux6ff`) ended with exit 75 "none could be promoted (status busy)": promotion chases a tree that peers edit continuously; the flight retries.
- No new generation under `~/.local/share/semio/repo/g` (still 4, newest 05:38) and no new store publication yet (newest `001797568687188-0daf1ebf7703e58c`).
