# Lane CFG Result (12/11 Midday): g1-m07 unowned Cargo flag, g1-m12 dispatch 101

## Done
- Rule located: `admitCargoCompilerFlagsV1` in `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/⚙️configuration/🎟️admission/🟦️.ts`, called through `readCargoCompilerConfigurationV1` from `withRepositoryCargoConfigurationOwnedV1` (repo ingress `⚙️configuration/🟦️.ts:248`). Every flag in `.cargo/config.toml` (and RUSTFLAGS-style env) must be listed in the schema `🧬️schema/🔣️.json` (`Protocol.const`): `-C` flags in `codegen`, `-Z` in `unstable`, everything else in `values`. The refusal names the owner file and the exact path.
- Cause of m07: `.cargo/config.toml` `[target.wasm32-wasip2]` gained `-Z share-generics=yes` (ticket 26/11/22 fem-wasm-size); the schema did not own it, so the repo-mcp stage's install (`build:neutral-child`) failed with the old untyped error (log `ready-log-repo-mcp-failed.txt`, 12/10 17:45, `semio-source` lines 53/78/84/91 of the old admission file).
- The ownership is now declared in the working tree (staged by a peer): `share-generics=yes` in `unstable`, typed `UnownedCargoCompilerFlagErrorV1` (en/de, names flag + owner + path), corpus cases `wasm share-generics` (accepted), `share-generics other value refused`, and `flagRefusals`. No further edit needed by CFG.
- Other copies of the wasm-plugin flag line (offload wasm-cdylib/native-link fixtures, os dev staging test, host-capacity warden fixture) only mirror flags already owned; they do not need `share-generics`.
- g1-m12: `ready.json` is `ready=true` (08:10 12/11, refreshing stage repo-mcp in background). The 101 fault (`58a5f46e`, log 06:49) was a native `repo` dispatch probe exit 101 after the offline lockfile notice (`pin-project-lite` not in shared registry, no network grant: "stays as captured", non-fatal). It self-cleared; the tail holds the old fault string only.

## Verified-by
- `repo test-file` on the admission test file via MCP: 3 pass / 0 fail (snapshot sha256:5015388a85d5, exit 0) -> the declared schema accepts the current `.cargo/config.toml` flags and refuses unlisted ones.

## Not done
- g1-m07 itself: `ready.json` last updated 12/10 17:53 (state backoff, digest ed4ca6f2..., 69 attempts); the worker is silent, so it still runs the pre-fix tree. It needs a replica catch-up and a retry, not a code change. Not run: no direct reproduction of the repo-mcp stage on m07.
- m12 root cause of the 101 not reproduced; only the full stderr beyond the usage dump is missing from the log. If it recurs, capture the dispatch stderr before the usage text.
