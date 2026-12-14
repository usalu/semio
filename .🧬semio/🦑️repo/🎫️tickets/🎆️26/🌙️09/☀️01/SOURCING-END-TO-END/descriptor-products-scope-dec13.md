# Descriptor emitter under Products scope — 2026-12-13

The managed React owner captured cut `62fa79adf8db28004908a6bedb43bb619aeb83e1862d081ba620ed379ea1c45c`. Prerequisite attempt `2eefee62-851e-4581-af47-5645f205e921` reported that the descriptor emitter was not published and would be built. No completed emitter or component verdict was available at this observation.

The actual `ensureFreshDescriptorEmitterV1` constructs the artifact request from the selected Products partition. Its `descriptorEmitterAbsentV1` returns the missing state when any required publication file is absent; the source and Cargo freshness inspection occurs only afterward. The logged result is therefore a missing selected-store publication, not evidence of stale inputs. Products-only relocation selects a different Products store and does not establish custody of an earlier publication in the default store. Normal build and pin publication preserve that ownership; shared Dependencies and Rust stores may warm compilation but do not by themselves prove emitter reuse.

The earliest genuine failure evidence is the same owner’s prerequisite terminal event and any Cargo diagnostic; no separate build, copy, or reuse bypass was started.
