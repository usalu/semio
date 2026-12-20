# Release Compiler Progress

The active progress router recognizes numeric `cargo:release-compile:artifacts:<count>` with English and German rendering. The schema and producer now report non-fresh compiler-artifact records with output filenames at a ten-second cadence and a final unpublished count; machine-record output remains unchanged. The earlier label-based protocol had no matching typed router consumer.

The native build also imported a missing unit reporter. It now classifies broker-completed records as restored, compiled or failed and emits the existing `cargo:release-compile:units:` router contract. The artifact admission broker passes completed observations to the producer, including cache and failure outcomes.

Focused tests passed 5/5 via repo light tool run `20261220T144136555Z-50498-hl8sej`, including the existing neutral case fixture, SQLite oracles and bilingual routing. The broader test-file invocation was stopped after waiting; no heavyweight build was started.
