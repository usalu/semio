# Plugin reactor warning test missing from source cut

Read-only review of the eight changed OS plugin Rust files between retained cuts `ef603d150f0f` and `40b36af011ff` found one concrete test-only missing path. The current `⚛️reactor/🔄️turn/🔦️more-work-sources-and-tracing/🦀️.rs` adds:

```rust
#[cfg(test)]
#[path = "../🧪️tests/🧮️memory-warning/🦀️.rs"]
mod memory_warning_tests;
```

The relative path resolves to `⚛️reactor/🔄️turn/🧪️tests/🧮️memory-warning/🦀️.rs`. It is absent from both cut `40b36af011ff` and live tree (`20261228T125904464Z-24033-83to1o`). This is a missing source for test-enabled compilation, not a demonstrated production-WASI failure. No author bytes or relocation evidence were obtained; no source was changed.

Other checked immediate seams exist in the same cut: the Select All configuration callback is declared in both app/editor traits, forwarded by the editor wrapper and invoked with an existing captured-window type; segmented download retirement exists in the reactor app trait, runtime route, component owner and instance implementation. These name/signature observations do not constitute a compiler or behavioral proof. Source comparison `20261228T125818900Z-21902-zbg5il`, bounded callsite and definition scans `20261228T125826787Z-22312-5jrad8`, `20261228T125838859Z-22787-0x4c9n`, and `20261228T125848533Z-23111-p0qklp`.
