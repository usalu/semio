# Repo Entry Capture Crash

## Cause
`readCapturedRuntimeEntryCommandV1` validates the captured command against `📥️capture/🚪️entry/🧬️schema/🔣️.json` (`Command`). `arguments[1]` is the stdin loader (`buildSourceClosureStdinLoaderV1`), capped at 32768 characters. Another machine grew the loader in `🔏️closure/🍞️bun/🟦️.ts` (streamed snapshot reader and lazy file reader). Measured with `measure-entry-command.ts`: the loader is now 34855 units (34907 bytes), so it crossed the cap. The 2-in-10 failures were runs that saw the loader mid-growth. Once it exceeded the cap, every run failed. The input size (16 MiB cap) was not the cause: its own check passed first. The environment and digests were fine.

The closure schema (`🔏️closure/🧬️schema/🔣️.json`) already allowed `maximumLoaderBytes` 65536, so the two policies had drifted apart.

## Fix
- One owner: the entry schema (`Policy.maximumLoaderBytes`, now 65536) is the single source. The closure schema no longer carries `maximumLoaderBytes`; `🍞️bun/🚚️launch/🟨️.mjs` and its test read the entry schema. The remaining literal is `Command.arguments.items.maxLength` in the entry schema (JSON Schema cannot take a const as a bound); a test asserts it equals the policy value.
- The generic Script JSON string bound (`maximumStringUtf8Bytes`, 65536) also caps the loader, so 65536 is the effective ceiling of the transport.
- `readCapturedRuntimeEntryCommandV1` throws `Closed captured runtime entry command required: <up to 8 validator errors>` (field path and limit, never content).
- Size test (entry tests): the real stdin loader must stay at or below 75 percent of the bound (now 34907 of 49152 bytes), so growth is flagged early. A second assertion checks the refusal message shows `/program must contain at most 256 character(s)` and not the input content.

## Exit 130 of `repo test-file`
Findings (no root cause in `repo` found):
- Not stdin or TTY: detached runs with a new session and stdin from /dev/null still end 130 (also 143 once) after 43 to 53 seconds.
- The door process receives no SIGINT, SIGTERM or AbortController abort (traced with a preload) and returns the code of its child. The child (the closure-loader `bun --eval` process running the inner command) sat in uninterruptible state for the whole time, then ended by signal.
- The host is under severe memory pressure (swap 7.6 of 9.2 GB used, about 90 MB free pages) and runs the host warden (`🌡️host-capacity/🛡️warden`), which sends SIGSTOP/SIGTERM/SIGKILL to build processes in danger. The most likely sender is that warden; not confirmed, because it needs the warden journal or a root trace. Shard driver runs 4 to 6 fit the same pattern.
- No code change was made for this; a fix needs the warden decision log of the failing minute.

## Verification
- `bun test` directly on the live tree (`repo test-file` cannot finish here, see above): entry tests 4 pass, 0 fail; launch test 1 pass, 0 fail.
- Schema check under node (`verify-entry-schema.ts`): the real loader is accepted.

## Why the fix did not reach real runs (sealed tool)
`repo` runs from a sealed, promoted snapshot of its own sources (`🏗️build/🏛️sealed`, default mode `sealed`): the banner "Tool code pinned for this run ... Edits to the tool by others do not reach it" is by design, and the door hash `140e7911d4a3` is the door script's own entry. Edits to the tool reach a run only after a promotion (`SEMIO_REPO_SEAL=promote repo`, then `SEMIO_REPO_SEAL=promote repo cargo ...` for the kernel); the build guide names the landing gate as the only promoter. Nobody had promoted since the loader grew, so runs kept the old entry. No key bug found; promotion is explicit and the closure is captured on promotion.
After promoting, sealed runs failed in the partition pin. Root cause: the inner command (running on the snapshot) keyed the kernel as `relative(snapshotRoot, kernel.entry)`, the module URL pointing into the live tree, giving `../../../../Documents/semio/...`, while the door pinned `relative(liveRoot, ...)`.
Fix: one definition, `repositoryCommandKernelKeyV1(entry)` in `⌨️command/🧭️selection/🟦️.ts` (path below the repository root that owns the module, independent of the caller's root), used by `⌨️command/🏃️invocation/🟦️.ts` (lookup) and `🏛️sealed/🚦️trampoline/🟦️.ts` (pin). Test: `🧭️selection/🧪️tests/🟦️.ts` (key never starts with `..`, ends in `/🦀️cargo/🟦️.ts`, same from any working directory, for every fixture case).
Verification: selection tests 6 pass; after promotion (exit 0; one earlier promotion was blocked by a peer's half-written `store-gate/🟦️.ts`, healed by the peer), sealed `repo cargo --store=shared --configuration=prototype -- check -p semio-framework-trace` passes the door pin, `build:source-admission` and the generated-source steps. It then fails in "Native Cargo owner preparation" with `Preparation queue and executable belong to repository admission` (`📋️native-orchestration/📥️invocation/🛠️preparation/🟦️.ts:43`), an unrelated, peer-edited area.

## Preparation executable identity (`Preparation queue and executable belong to repository admission`)
The refusal now prints both values. Measured on the failing run: the lease directory was equal on both sides; the program differed. The outer admission declared `<original root>/.../📜️script.ts`, the inner process (running on the promoted snapshot) declared `<snapshot code root>/.../📜️script.ts` from its own authority, and the check compared the strings.
Fix (`⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🛠️preparation/🟦️.ts`): one constant for the program's repository-relative path; `repositoryCargoPreparationProgramAdmittedV1(authority, program)` admits the program from the authority's original root or its code root, nowhere else; `repositoryCargoPreparationDeclarationV1(authority)` derives the declaration from the original root and is used by both the declaring process (`📋️native-orchestration/🟦️.ts`) and the check. Tests in `🛠️preparation/🧪️tests/🟦️.ts` (5 pass).
Verification: after promotion, the sealed `repo cargo --store=shared --configuration=prototype -- check -p semio-framework-trace` ends `Finished prototype profile`, EXIT=0, without `SEMIO_REPO_SEAL=live` (`live` is refused as a value; allowed are `sealed` and `promote`).
