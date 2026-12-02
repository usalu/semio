ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H357/s1, s2, s3 (independent, bases = live; gate check passed for each via repo land check on worker gates, nothing applied)

# Result H357 (three live reds)
Proof: `repo land check <stage> --lane H357` (typecheck, suite-law, declared tests all passed); no live file edited, no overlay symlink.

## s1 (/private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H357/s1) host-capacity (7 files)
- waitingUnreachable: a peer landed the identical union edit in decision/🟦️.ts at 06:45 (staged copy was byte-identical), so the file is dropped from s1; the 335,473 gate error is gone on live. Typecheck of the 54 importers still showed three red importer tests, fixed here.
- Touching decision pulls 54 importers and its declared host-capacity tests, which were red on live from the same unfinished elastic-capacity edit; repaired so s1 lands alone:
  - tests/🔮️sqlite/🟦️.ts oracle: a held request that cannot drain only reserves while waited < wait.agingMilliseconds (product rule in decision since 05:42; oracle lagged).
  - tests/🧫️fixtures/🔣️.json: stored expectations regenerated from the oracle (reachableMegabytes added to rampCases and rampCorpus; 3 corpus and 5 ramp-corpus cases changed by the aging rule); product equals the regenerated corpus on all 4 sets.
  - estimates oracle (Python) ramp_request emits curveMegabytes for measured vectors like rampHostRequestV1; fixture regenerated, only the 16 measured ramps change.
  - warden/🧪️tests/🟦️.ts: ceilings fixture lacked required enforcement ("report"), TS2741. NOTE: H310 warden-types also touches this file: land s1 first or rebase.
  - elastic-curve test: row.name! (TS2769); agent-sessions adapters test: cast to Record<string,number|undefined> (TS2352).
## s2 (/private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H357/s2) roles test
Product defect: no. admitRepositoryDependencySelectedRetirementV1 now delegates the current-bindings checks to the exported requireRepositoryDependencySelectionCurrentV1 (needs ownedBindingCounts, refuseCachingV1), which the source-extracting test never loaded (ReferenceError -> refused). Test now extracts both functions, supplies a scope name and owned counts; SQLite oracle unchanged.
## s3 (/private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H357/s3) broken cargo oracle
Cause: test scratch dirs live in .cache/scratch inside the checkout, so cargo inherits .cargo/config.toml (rustc = ingress script, rustc-wrapper = repo); the ingress refuses unissued compilers, cargo emitted no JSON, errors map empty. Reproduced locally with a spawnSync spy. Fix: cargoEnvironment sets RUSTC_WRAPPER="", CARGO_BUILD_RUSTC_WRAPPER="", CARGO_BUILD_RUSTC="rustc"; cargo run gets CARGO_BUILD_BUILD_DIR=target (no shared repo build dir pollution).
