# Live projection-work source boundary

The 38191 release failed Rust source admission on the live `projection_work` module. At 16:57:51, `🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🛫️encode/🦀️.rs:7–12` declares `#[path = "⏱️projection-work/🦀️.rs"] mod projection_work` and re-exports six helpers; the authored target does not exist. The corresponding helper definitions are still inline at lines 76–122, so a completed move must also remove the original definitions. In addition the same file imports `TextReadView` twice, at lines 2 and 13. Merely creating the target leaves duplicate names.

The file was concurrent in-flight source. This inspection made no production edit and ran no build. Evidence `20261228T165638161Z-27235-gjj58u`, `20261228T165720065Z-28855-n2ff2j`, and final state `20261228T165751207Z-30048-f51wjw`. Recheck the live source before retry, as another worker may finish the move.
