# Darwin emitter ContainerProps blocker

The `0dfdfb18e5e2` native log lines 5181-5199 reports the kernel JSON `native_json_codec!` projection at `🧰️framework/🔨️modules/🎠️kernel/📤️return/🔤️json/🖼️ui/🦀️.rs:243-262`. At this audit, the live projection still ended at `drop_overlay`. The actual public `semio_ui_contract::ContainerProps` in `🧰️framework/🔨️modules/🖱️ui/🧬️contract/🧩️component/🎨️basic-widget-props/🦀️.rs:49-51` has the additional `capture_destinations: UiFixedList<CaptureDestination, 1>`; its five-field `CaptureDestination` and the container field also appear in `🖱️ui/🧬️contract/🧩️component/🧾️fields/🦀️.rs:10-11`. This is a missing projection, not evidence that the actual field is inaccessible. A wildcard would lose the capture destination data.

The proc macro entry `🌱️value/✨️derive/🦀️.rs:121` delegates `native_json_codec` to `native_json_borrow::codec`; the caller owns its mirrored projection and should project the actual CaptureDestination fields and list. The kernel JSON file already uses the fixed-list skip-empty policy for other lists. No edits or compilation were performed. The parent owns the repair.

## Live follow-up, 20:22 UTC

A bounded search of Rust `ContainerProps {` across framework, Sourcing and hub found no further omitted field: production and test literals include `capture_destinations`; partial patterns use `..`. The multiline contract builder and round-trip fixture were checked separately. The current kernel projection now includes the five `CaptureDestination` fields and bounded list at lines 243–274, while the component field catalogue has both. This is a static search, not compiler proof; no additional missing projection was identified.
