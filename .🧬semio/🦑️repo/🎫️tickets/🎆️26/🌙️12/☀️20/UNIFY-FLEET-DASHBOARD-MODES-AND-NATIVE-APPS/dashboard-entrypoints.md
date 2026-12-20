# Dashboard Entry Points

The dashboard Rust binary entrypoint `🔨️modules/🎛️dashboard/🚪️entrypoint/🦀️.rs` forwards argv to `semio_framework_repo_dashboard::run`. The root `🔨️modules/🎛️dashboard/🦀️.rs` owns `run_selected` and the `NATIVE_VERBS` dispatch table. The `dashboard` verb calls `dashboard_terminal::run_with`; other verbs delegate to preferences, daemon, inventory, and `dashboard_cli`. Mode selection belongs at this dispatch boundary, with argument schema and localized usage updated together.

`🔨️modules/🎛️dashboard/🧭️cli/🦀️.rs` implements task commands using registry resolution and daemon control. `🔨️modules/🎛️dashboard/🌀️daemon` and `dashboard_wire` supply shared workspace services and transport. `📂️workspace/🖥️view` contains terminal view behavior. `🌳️command-tree` builds the registry tree. No dashboard web server dispatch appeared in the Rust dashboard tree; the HTTP module found there probes task readiness.

`⌨️usage/🦀️.rs` has English and German usage plus verb flag inventory, with unit tests checking documentation alignment. Journey-driver provides real binary pseudo-terminal scenarios and isolated workspace fixtures.
