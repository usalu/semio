# Draw Crate and Descriptor Verification (2026-12-15)

Scope: `semio-s-plugin-draw` no longer exists as a package. Its successors, in the Hub workspace `🌎️hub/Cargo.toml`, are `semio-hub-draw` (`🌎️hub/🧩️compositions/🖍️draw/📦️packages/🦀️rust`) and the cdylib `semio-hub-draw-component` (`.../🧩️component/📦️packages/🦀️rust`, descriptor pair at `🌎️hub/🧩️compositions/🖍️draw/🧩️component/`). Both were verified.

No product code changed, so no tests were added. The shared `repo cargo` gate queued behind a 4255 MB cargo-growth reservation that peers' grants blocked. The plain-rustc fallback pattern was used instead (`draw-crate-plain-dec15.sh`, `draw-descriptor-emit-dec15.sh`): nightly-2026-07-20 cargo, private target dir, `-j 1`, under `repo capacity run --memory=<N> --cpu=1 --jobs=1`. One refusal reported 1020 MB available; the final runs used the 2600 MB grant after the coordinator's headroom note.

## 1. Native check and tests
- `cd 🌎️hub && repo capacity run --memory=1200 --cpu=1 --jobs=1 -- cargo check -p semio-hub-draw -p semio-hub-draw-component --tests -j 1` finished `dev` in 5m45s, exit 0. The only warnings were in framework dependency crates.
- `cargo test --no-fail-fast -j 1 -p semio-hub-draw -p semio-hub-draw-component` (2600 MB grant), exit 0:
  - `semio-hub-draw` lib: 3 passed, 0 failed.
  - `semio-hub-draw-component` lib: 1 passed (`descriptor_is_fresh`), 0 failed; doc-tests 0.
  - 4 tests passed in total.

## 2. Descriptor pair
- Regeneration is the `descriptor_is_fresh` test with `SEMIO_DESCRIBE_EMIT_DIR`, the same route as the sibling ticket's `regen-descriptors.sh`: `SEMIO_DESCRIBE_EMIT_DIR=<dir> cargo test -p semio-hub-draw-component --lib descriptor_is_fresh`.
- Run `a` emitted `draw/🔣️.json` and `draw/🛂️.descriptor.semio`. The test passed, so the committed pair already equals the assembled one. `cmp` against the committed files showed both byte-identical, so the regeneration is a no-op and no descriptor file changed.
- Run `b` (rerun) was byte-identical to run `a` for both files, so the output is stable.
- Committed sha256: `🔣️.json` 64b49303fab27a7ccbaf7c858741f251954175e2e424a181cbb63997aa8c3f1c, `🛂️.descriptor.semio` c232bd50049f4106e6689bd626321e1d7e2c3b4b1ada080b24d4711ed9d1ca46.
- Registry check: `repo tools exec --light bun -- verify-draw-registry-26.ts` reports "descriptor gate: 1/1 crates own a verified 🔣️.json + 🛂️.descriptor.semio pair", `errors: []`. The only warning is that no shipped release component exists under the crate's `dist/components/release`; that is expected because the wasm build was skipped.

## Incident
An earlier private target under `T/🗑️generated` was deleted mid-run by a concurrent cleanup. The logs and target dir were moved to the session scratchpad and the build was rerun.
