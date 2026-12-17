# WFC Guest and Job API Audit

The Hub component invokes plugin_exports with WFC mounted policy, plugin factory and the WfcApps dispatch fleet. The Hub registers five artifacts and their mutation rosters and activation kinds; five inference factories are registered. Bitmap installs its retained inference service from its artifact subset, explaining its absence from the other four explicit routed_inference registrations.

The inspected direct `semio_plugin_reactor_jobs` consumers reference public definitions: BoundedJob, factory, admission, close, registration, identity and cancellation helpers, actor job provider, public ABI methods and reserved job driver. The recent IoRunControl and SqliteSnapshotControl exports are present. Static inspection found no further high-confidence missing API in these direct references; it does not establish compilation, guest startup, or behavioral correctness. No Cargo build was run.
