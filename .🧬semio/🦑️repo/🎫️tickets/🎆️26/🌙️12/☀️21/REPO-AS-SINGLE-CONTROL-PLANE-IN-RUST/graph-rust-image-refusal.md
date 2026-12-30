# Graph reads refused with "partition image `rust` is missing" (macOS, 2026-12-21)

## Root cause

- `read_repository_charge` (`📦️budget/📥️opening/🏪️store/🔒️custody/budget.rs`) walks every authored partition and requires a published receipt `<partition>/image.json` for the charged partition and for every partition the policy marks `essential` (`rust`, `leases`). A directory partition is legitimate (`fixed.dir` plus `image.json`, like `t`, `d`, `l` here); the defect is the missing **receipt**, not the backing kind.
- On this host `.cache/b/r` holds only an unreceipted `m/` tree (no `fixed.dir`, no `image.json`): the retired fold-safe compiler directory. The compiler substrate lives in `~/.l/3f08/x/p*/fixed.dmg` (`darwinCompilerParent`, short-root, not checkout-relative), so nothing re-births `b/r`.
- `.cache/b/g` (graph), `p`, `s`, `n` do not exist either: the graph partition itself was never born (see `☀️17/SATURATE-.../graph-storage-backend-refusal.md` §1.5). The first missing image in authored order was `rust`, so the refusal blamed the one partition a graph read has least to do with, and hid that `graph` is unborn. Fixing only `rust` would just move the refusal to `graph`.
- `repo doctor` printed "nothing to read" because `graph_probe` returned `Unavailable` when `<graph>/m` is absent, before any storage fact existed; the storage probe does not know which images a graph read needs.

## Decision

Neither relax the contract nor add a fallback: the `essential` flag is the authored anchor of the ledger (`rust` strict storage, `leases` read leases) and the pinned test `a_read_needs_its_own_and_the_essential_images...` keeps it. The clean fixes are diagnostic truth plus the owner's command:

1. Refusal names the right partition: all missing needed images are collected and the one the read is about (graph) is blamed first (`blamed_image`), else the first missing essential one.
2. `repo doctor` reports the cause: new rule `graph.image-missing` (error, owner `storage`, data `partitions`, fix `repo setup native`), fed by `GraphFacts.missingImages` computed by the probe from the authored budget policy (graph + essential partitions outside the short root, checked at the machine-state routed partition directory, which also replaces the plain-join path the probe used before).
3. Provisioning (births `b/g`, `b/r` receipts) is the TS opener's job via `repo setup native` / `repo tools setup all`; not run here (host state, no reinstall).

## Files

- `📦️budget/📥️opening/🏪️store/🔒️custody/budget.rs`: `blamed_image`, aggregation, test.
- `🩺️doctor/🔎️probes/🦀️.rs`: `missing_graph_images`, `graph_probe`; test in `🧪️tests/🔎️probes/🦀️.rs`.
- `🩺️doctor/🧮️analysis/🦀️.rs`, `📖️rules/🔣️.json`, `🧬️schema/🔣️.json` (`GraphFacts.missingImages`), `🟦️.ts` type.
- `🩺️doctor/🧪️tests/🧫️fixtures/🔣️.json` + `📄️oracle.json`: case "graph image missing names the partitions and the command".

## Status

Edits are in the tree; compile and tests are not yet confirmed: `repo test-rust` failed with `test-rust-policy-violates-its-schema` (another agent was mid-edit on test-rust policy/schema) and `repo cargo ... check -p semio-framework-repo-cache-custody -p semio-framework-repo-doctor --tests` sat in the capacity queue (output `🗑️generated/check2.txt`, ends with `DONE exit N`). The oracle fixture case was not added (needs a generated oracle row; run the `zz_temporary_print_oracle_rows` helper with the case name as filter, append case and row at the end of both arrays). Tests added: `a_refusal_blames_the_partition_of_the_read_before_an_unrelated_essential_one` (custody), `graph_probe_names_the_unpublished_images_a_graph_read_needs` (probes).

## Follow-up: platform-correct provisioning command

- `repo setup native` is Linux/Windows only (`[native] unsupported platform macos`), so the first rule was wrong on macOS.
- Who births partitions: no CLI verb births `graph` directly. The Rust sealer only writes into an existing store (`write_existing_repository_graph`). The `graph` image is born as a side effect of the TS opener `withRepositoryCacheStoreV1(workspace,"graph",...)` inside `withRepositoryBuildGraphArtifactV1` (`📦️budget/🕸️graph/🟦️.ts`), reached by task runs (`🏃️task/🤝️shared`), the cargo acquisition issuer and the graph service. That opener first admits the compiler `rust` partition, which on macOS is the `darwinCompilerParent` image born by `repo tools setup all` (the `x/p*` images under `~/.l/<hash>/` came from it). `tools`, `dependencies`, `leases`, `diagnostics` here got their receipts from those same opener-driven commands on 2026-12-17.
- Fix: the doctor rule's command is data. `graph.provisionCommands` in the doctor policy (schema-required) maps platform to command (`darwin` → `repo tools setup all`, `linux`/`win32` → `repo setup native`, `default` → `repo cache status`); the analysis fills `{command}` from `facts.platform`. Test: `analysis::provision_tests::the_image_finding_names_the_command_of_the_platform`.
- Not run: `repo tools setup all` provisions every missing pinned tool (bazel, cmake, docker, ffmpeg … downloads) and would change host state well beyond this task, and its effect on `b/g` and `b/r` is unproven; `repo graph --graph-policy fresh` takes hours. So whether `repo show projects` answers afterwards is untested. The `darwin` command is the best-evidence choice from the code, not a verified fix.
