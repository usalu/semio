# Native Verification Blockers

- The sealed trampoline calls claimBackgroundPromotionV1 and nameBackgroundPromotionV1, neither of which is defined in the sealed module. It also requests the absent joined and background localization keys. Running repo tools exec fails at the first missing function. A complete repair must preserve atomic coalescing, process lifecycle, failure recovery, and bilingual notices; substituting another API or bypassing promotion would change policy.
- The CLI Cargo manifest references the missing semio-framework-repo-mcp-front crate. Its entrypoint depends on that crate's launch::plan and launch::serve. The existing semio-framework-repo-mcp crate has different APIs, so merely pointing the dependency at that manifest is incorrect. repo limits confirms the missing manifest.
- The same limits check reports Cargo.lock drift for semio-framework-replica-engine and semio-framework-schema-validator.

No source files were changed in this investigation.

## Follow-up

The concurrent promotion author restored the previously missing exports and added explicit handling of an incomplete promotion module. The installer reported removing managed snapshot 9916f1152a1e; only snapshot 20b15388557f remains, captured while the front crate was absent. The installer is waiting for source quiet after the failed build.

Independent Rust parsing passed for all 15 generated spec-trace twins using repo tools exec rustfmt -- --emit stdout. This verifies syntax, not type checking or runtime behavior.

## Cargo compiler flag rejection

The active sealed task kernel 6df9fa8dbeab uses an older compiler-flag admission schema whose unstable list does not contain share-generics=yes. The current and captured repository .cargo/config.toml declare -Z share-generics=yes under target.wasm32-wasip2. The sealed admission implementation checks all target flag sources, including wasm, before selecting the native target, and thus rejects this authored flag with generic reference b8553092. The current live schema already admits the flag and its live implementation names the unowned flag and owner in bilingual diagnostics.

The supported recovery is to promote the current implementation with the normal verified promotion gate, then retry reinstall and the native test. A promotion was started through SEMIO_REPO_SEAL=promote repo tools exec bun -- --version. The previous door promotion recorded a capture failure, Attempting to change value of a readonly property; the retry outcome must be checked before declaring recovery. No admission bypass or installed-stage change was used.

The verified promotion completed with exit 1 and did not move the door pointer. Its door capture reported Attempting to change value of a readonly property, and its dependencies capture reported ENOENT on build/graph/inference/workspace-store. A separate live source capture through repo tools exec bun reproduced that missing-directory error with a stack in directoryIdentityV1. The absent workspace-store module remains imported from graph/load and graph/inference/owner-discovery/farm/deriver; those graph files have concurrent edits. Restoring a coherent graph closure and resolving the readonly capture failure are prerequisites to verified promotion; retry promotion and then reinstall only after those sources settle.

## Foreground reinstall and registered compiler fallback

The foreground reinstall in run 20261210T140322862Z-25346-0nqok0 exited at the old sealed compiler’s flag refusal b8553092. The registered Cargo tool could read manifest metadata for all 23 DIN EN 16798 workspace members. Native dependency resolution then reached compiler ingress and was refused because an authentic enforcing store must be supplied by the repository launcher. The production pack refresh through that launcher still terminates at the stale capacity contract. Existing pack assets were left intact.

## Retry on 10 December at 15:27 UTC

The managed example-pack producer again reported that the installed repo does not match the checkout contract. No verified current-schema pack regeneration was observed.
