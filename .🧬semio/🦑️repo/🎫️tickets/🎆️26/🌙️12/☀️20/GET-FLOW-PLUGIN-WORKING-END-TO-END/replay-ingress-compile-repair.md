# Replay ingress compile repair validation

The full captured `flow-describe-singleton-b05.log` has three E0425 errors, all `semio_plugin_ownership::granted_effect` references in replay ingress at lines 122, 146 and 148. Before this worker first read the live source, another shared worker had changed all three to `semio_plugin_ownership::bounded_ownership::granted_effect`. The public ownership crate root mounts `bounded_ownership` and its source defines `pub fn granted_effect`; no old root-qualified calls remain in plugin Rust. The unavailable archive authority remains a typed refusal. This worker preserved the concurrent edit.

Current replay-ingress SHA-256 `4d3329237a9c3de75ac01f8290d5ddb12e283764dd5303738d7c083fe337507f`. `repo limits` reported 259,859 / 262,144 physical bytes for the envelope test host, near but not over. This is source-level validation; no native compiler was run.
