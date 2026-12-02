STAGED, check pending (lander checks it; my queued land check was cancelled before it started, per rule 15:40): /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H393/stage (25 changed, 5 new files). Nothing ran: no test, typecheck or land check. W/result-H391.md did not exist.

# H393: persistent tool store outside the disposable cache images

## What
- New module `🧰️tools/💾️store` (schema-first: `🧬️schema/🔣️.json` Protocol `directory=[".cache","tools"]`, bilingual refusal texts): `toolStoreRootV1`, `toolStorePathV1`, `requireToolStorePathV1`. Built on `machinePathV1`, so it lives below the machine state directory (or the checkout's `.cache`), on the checkout's device, never inside `.cache/b/*/m` images. Layout stays content-addressed by the pins (`<tool>/<version>/<host>-<sha16>`), so the store starts empty and fills on demand; no migration.
- Tool registry: new partition `store` = `.cache/tools`; the `provisioned` locators of go, uv, micromamba, cargo-nextest, cargo-llvm-cov, wasm-opt, repo-watch and the managed CPython locator resolve there. bun, bazel, tectonic stay on the image (open item).
- Every path builder / reader / writer of those tools now goes through the store primitive: tool-setup (`toolsRoot` of the context = store; bun/bazel keep `imageRoot`), `tools prepare` + `environment` scripts, Binaryen (`binaryenDirectory`, `prepareBinaryen`), repo-watch (journal worker, graph service x2, resident-watcher provisioner via registry), styling python builder, dependencies/native (go, uv, interpreters), suites/python, toolchains roots (`toolchainRootsV1().tools`), slice-lab go seeds, launcher + native bootstrap go lookup (sh + ps1).
- Tests: store fixture (5 cases) + independent Python oracle (`💾️store/🧪️tests`), resolver test "pinned Go found in the store, never in the image" (declared state dir too), toolchain-pins law updated, wasm-tools fixture, bootstrap toolchain test.

## Open items (not done)
- bun runtime, bazel and the Nx toolkit stay in the `tools` image: prepareBun is coupled to the tooling-headroom/publisher recovery and the warden/launcher recognise `.cache/b/t/m/bun/`; moving them needs the warden pattern, Go launcher `runtime-provision` and tool-setup bun family changed together.
- Rust toolchains (`.cache/b/r/m` cargo home / rustup `b/` in the tools image) not moved.
- Zero-touch provisioning with progress is the existing per-tool provisioning (`repo tools setup`, prepare scripts with their own progress/cancel); no new generic `ensure` primitive was added (it would have had no caller). The image is still opened by prepare scripts for lease/environment; only the destination moved.
- Release build self-install of prerequisites not addressed.
- Old image content is reclaimed by the existing recovery; nothing deletes it here.
