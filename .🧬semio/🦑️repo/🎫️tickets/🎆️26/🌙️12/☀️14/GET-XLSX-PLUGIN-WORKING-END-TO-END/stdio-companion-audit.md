# Stdio Companion Source Audit

Read-only bounded audit while `semio-hub-stdio-component` compiled in the coordinator's guarded lane:

- The component's only Rust source uses `plugin_exports!` with `MountedOwnerPolicyV1::INTERACTIVE_COMPONENT`, the same macro shape as the successfully built XLSX Office prototype. Its `semio_hub_stdio_router` path matches the direct `semio-hub-stdio` dependency's declared `[lib] name`.
- The root Stdio assembly references the Markdown editor and viewer registrations, which are declared dependencies. Both `AppCreate::create` implementations match the current trait's definition, including mounted policy and entity identity authority.
- Searches over Hub Stdio and Markdown sources found no occurrences of the previously failed `semio_framework_value_native_decoding::NativeRetirementDecodeControl`, private `action.effect`, or the three superseded receiving-operation variants.
- At inspection, `attempt.zXzj6q/semio-hub-stdio-component.stderr.log` contained no `error[...]` or `error:` lines. The compiler was still running. This source audit is not a compilation or runtime verdict.
