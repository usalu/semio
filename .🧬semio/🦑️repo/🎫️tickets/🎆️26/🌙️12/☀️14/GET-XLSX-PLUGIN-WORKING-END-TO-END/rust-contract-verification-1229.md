# Rust contract verification, 2026-12-29

The live DSL record encode trait defines all four methods previously missing from the frozen build: `projection_work_demand` (line 40), `projection_view_funded` (43), `projection_key_work_demand` (52), and `projection_key_view_funded` (54). The live Pack borrowed cursor uses these methods on `dyn FieldProjectionSource` with compatible visible argument counts and return handling (lines 70, 76, 152–154, and 176). This source inspection does not establish that the current workspace compiles.

The cursor package manifest names the package `semio-framework-pack-record-encode-cursor`. A targeted Cargo check with a guessed package name was cancelled while waiting for capacity, before it could validate either package. No source was changed. The shared native site log showed no rustc diagnostic when inspected; it was at `components:describe`.

The sealed graph query failed because its graph partition image is absent on this host. A fresh graph was not requested due to concurrent release work and memory pressure.
