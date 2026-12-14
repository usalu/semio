# Layout progress and development speed

## Current state

The signed release build is compiling its admitted source cut. Its verification log had reached over 6,700 lines at 19:41 CET. The mounted browser and native GPU runs are still pending. There is no dependable completion time while compile and release admission are still discovering failures. The next finishable milestone is the signed release followed by the two browser journeys on that exact candidate.

- The full source snapshot suite passes all 40 tests. Preparation now attests staged Cargo lockfiles after writes settle. A restart can reuse a retained overlay only after its strict receipt is accepted. Boundary tests also passed all 78 cases after restoring the private-ref policy.
- The native renderer now forwards the authenticated document-original host to the Canvas2D paint step and deduplicates identical selectors within a paint. The mounted test for this route is still pending. The native window image path now uses shared raster tile staging. The shared tests cover exact geometry, padding and upload backpressure, and Sharp independently checked the sample tile bytes.
- Native Canvas2D and window image inputs now accept GIF data URLs. The Canvas2D case reuses the language-neutral animated GIF fixture. The codec's independent pixel comparison passed previously. The new Canvas2D regression still needs to run through the native build.
- The first-party WebP lossless decoder now has native tests for literal and overlapping backreference commands. ImageIO independently produced the expected pixels. Completing the format, running it through the mounted surface, and supporting the lossy path remain open.
- The native build has exposed declaration and relay gaps as well as publication work-accounting errors. Work is in progress on the exact contract for owned query routing and on matching work accounting to the amount actually performed.

## Remaining verification

Run the signed picker, page-switch, private-original ZIP and exact Hub loan journey. Run the signed Draw pointer hold, finish and SVG commit journey. Mount Layout on native WGPU and verify exact protected reads, multi-tile sampling at seams, cancellation and off-page retirement. Measure the large-media path with the real caps and progress accounting. Exercise the same mounted journeys across supported runtimes where available.

## Resource use

The active work is divided among main integration, a Terra High native contract and relay lane, a Terra High WebP lane, and a Terra Low declaration and audit lane. The machine has 10 logical CPUs and 16 GiB of RAM. Signed compilation and focused checks overlap. Cargo admission has logged memory waits and grows compiler grants by unit. Forcing more large compiler jobs would compete for the memory the active build needs. The replica remains live and the build uses local native execution when the shared work fleet cannot admit the job.

## Long-term improvements

1. Publish reusable, content-addressed signed build inputs. Key them by the source cut, toolchain, lockfile set and build configuration. Keep a single producer and verify the receipt when another runner consumes it. This addresses repeated cold preparation and gives fresh and resumed releases the same convergence rules.
2. Run small framework contract checks before compiling a desktop product. Event declarations, wire shapes, package registration, erased adapters and host transport need a shared exhaustive conformance suite. That would surface missing publication lanes and missing owned relay wiring without rebuilding the WGPU graph first.
3. Maintain a mounted conformance suite for real plugin routes. Use shared neutral fixtures for browser and native tests, keep codec and pixel oracles independent, and verify authenticated source selection, chunk budgets, progress, cancellation and teardown on the actual dispatch path.
4. Schedule by measured CPU, memory and cache locality. Route independent tests to healthy fleet workers, reserve local memory for desktop linking and GPU checks, and publish the earliest meaningful failure separately from the full compiler log.
5. Keep raster decoding, tile staging and leases in reusable framework owners. A common job should carry source identity, transferable memory, backpressure and retirement from decode to presentation. The Layout canvas still needs the mounted path through that owner.

Last verified 2026-12-12 around 19:41 CET.
