# 🧊️ wgpu runtime-asset boot tests and canvas embed test

## 🔤️ `wgpu-runtime-assets` (2 failures) — stale tests, behaviour intact
- Cause: the tests searched `🎞️frame-worker/🟦️.ts`; `boot()` moved to `🎞️frame-worker/🔌️boot-and-plugins/🟦️.ts`.
- Behaviour there: instantiate wasm → `installRuntimeAssets` inside a catch that reports `runtime-assets-fault: …` and continues → `semioWgpuWorkerBootstrap`.
- Fix: both tests now run the real `boot()` once over a fake renderer module (`🧫️fixtures/🎞️fake-renderer/🟦️.ts`), fake host scope and fake network. The fake bootstrap marks the Worker closing and throws, which ends the run; the harness then resets `closing` and `lifecycle`.
- Laws: a 404 is reported, bootstrap still runs, nothing is installed, no fault; on success the order is exactly instantiate, install, bootstrap.
- Result: 7 pass, 0 fail (bun, via `ts-tests.sh`). Not run under vitest, the package script's runner.

## 🧱️ canvas `ownership` "facade re-exports" — stale count
- Cause: the scene crate now has two `include_str!`: the label-shapes schema and the glyph advance table (`🎬️scene/🏷️text/🔤️glyph-advances`, the table that measures labels without a font).
- Neither is a delivered asset (fonts, icons), and `include_bytes!` is still refused.
- Fix: the law now pins the exact two embedded paths instead of a count of one. This admits the glyph table as a deliberate embed; revisit if it should be delivered through the runtime asset port instead.
- Result: that test passes; the file is 9 pass, 1 fail.

## ⚠️ Open
- "the icon pack carries exactly the vendored SVG sources" fails: the generated icon pack lacks new SVGs (e.g. `dimension`). Needs `repo run @semio-tech/assets:build` (not run: no builds in this task).
