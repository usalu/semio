# 🧭 Cohort selection and browser policy, 29 December 2026

The pinned union host accepts `committed` (default) or `current` as its last argument; `site/upgrade.mjs` passes `SEMIO_OLD_COHORT`, defaulting to `committed`. Both select entries from the same full reviewed baseline SHA-256 `f9b8589c06436fa4e9a3011ca18ebb8cabf39abaf583c41d68a1bc24c960e97a`. The old `release.json` tree list must exactly match the selected cohort, every selected asset is checked against the baseline, and only selected exact paths may fall back. The current cohort also checks the old index, release receipt and distinct storage worker against the reviewed bytes. This does not claim the entire checkout is unchanged; run the installer baseline guard separately.

After an exact candidate is accepted, use the same path and baseline described in `UNION-GATE-1229.md`. To select the committed old root use `SEMIO_OLD_COHORT=committed` with `/Users/ueli/.sbct/pubtest`; to select the current reviewed old root use `SEMIO_OLD_COHORT=current` with `/Users/ueli/Documents/bim.semio-tech.com`. Both use separate ticket-generated work directories and the same new-only candidate. Each simulated union contains only its selected cohort, while the actual installer preserves both; both checks remain necessary. The current Pages checkout is served read-only.

`site/lib-1229.mjs` obtains the repository browser cache path and uses `browserLaunchOptionsV1` / `launchBrowserV1`; the upgrade preserves a persistent context and uses the same policy with the repository Chromium channel. Existing caller overrides of `PLAYWRIGHT_BROWSERS_PATH` are preserved. The repository policy uses SwiftShader/WebGPU and a bounded script heap instead of the prior macOS Metal flags, so timing data is not directly comparable across those configurations.

## Fixture verification

- `SEMIO_LANGUAGE=en repo tools exec --light bun -- <ticket>/site/union-server-test.mjs`, run `20261229T120359946Z-25435-9bf122`, exited 0: `PASS: committed/current pinned union isolation, HTTP and warm-cache ranges, collisions and invalid manifests`. It checks both cohorts, cross-cohort fallback refusal, wrong selected receipt, extra tree, altered current worker, invalid selection and existing collision cases.
- `SEMIO_LANGUAGE=en repo tools exec --light bun -- <ticket>/site/browser-runtime-test.mjs`, run `20261229T120304497Z-23173-wiw7v1`, exited 0: `PASS: repository browser cache and GPU policy with caller override; no browser launched`. This inspects options and cache selection; it does not prove a browser can launch or render.
- Node syntax checks passed for the shared helper, upgrade and host in `20261229T120409933Z-25949-uz2jrp`, `20261229T120409933Z-25948-h99wzp`, and `20261229T120409933Z-25947-i44tpz`.

No actual checkout was written, no real baseline was served and no browser was launched.
