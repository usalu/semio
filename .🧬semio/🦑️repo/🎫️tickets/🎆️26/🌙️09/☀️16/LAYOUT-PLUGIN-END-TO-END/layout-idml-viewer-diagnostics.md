# IDML wrap mode and Viewer retirement diagnostics

## Editor Transfer

The HMR-off browser run downloaded STEP. IDML did not download. Its exact first failure was `undeclared refusal app.message: layout.idml.text-wrap-mode []`. The two-minute download wait masked that error.

The demo producer and Add Frame use `box`. The inspector provides `none`, `box` and `contour`. The mapping now exports those canonical values and imports them from the corresponding IDML preference values. The interchange fixture applies the demo’s `box` value to a text frame, checks the wire attribute with the independent XML rewriter, and checks the value after reimport. It exercises both one-shot and streaming output. The pinned Rust syntax check passed and the managed native interchange test is queued.

One new browser download-wait vector reproduces the exact refusal. It failed before the wait recognized the diagnostic and then passed with the six previous vectors. The following Chromium run still needs to download and read the actual package.

## Viewer Fidelity

The run proved exact Editor Preview and Viewer agreement for 144 authored text pixels and both linked-image color counts (4,181 and 2,849). It failed its console assertion on the retiring Editor instance. The fault reports a close continuation callback. This is a separate fresh browser context with no IDML diagnostic.

The driver now enables the existing runtime diagnostics switch before navigation. The runtime logs the underlying original callback cause when that switch is armed. The acceptance check still requires a clean console. The driver parsed successfully. The browser rerun remains pending.

## Native interchange gate

The managed Cargo and repo test-file attempts both stopped before native test execution. Repo’s captured tool loader rejected the literal routing re-export because it was loading the package facade from a separate source snapshot root. It did not identify that importer as part of the authenticated implementation image. The source import itself is literal. The browser IDML download and the native interchange round-trip remain unverified.

The reader and writer now share one Rust mapping table. A managed standalone harness imported the production mapping and passed 12 vectors for the three canonical wire values, both directions, and unknown values. This harness does not exercise the ZIP package or the live command.
