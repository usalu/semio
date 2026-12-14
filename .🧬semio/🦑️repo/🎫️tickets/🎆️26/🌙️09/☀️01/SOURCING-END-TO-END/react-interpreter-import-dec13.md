# React Interpreter Import Repair — 2026-12-13

Managed attempt `react-deps-qualified-3840-dec13` captured `41cbcdf932f3dfb28d26a49e35c94274222ccf30d9d8253235db34636a3ff2ce` and exited 1 in descriptor compilation with seven E0433 diagnostics in owned interpreter runtime. There was no ready or History receipt. Its fresh `semio_os_store_replay` artifact crossed the prior supersession boundary.

The runtime already directly depends on kernel and SQLite snapshot crates. Seven references now use these canonical owners: three `RetainedTurnInput`, one `COMMAND_PAGE_MAXIMUM_BYTES`, and three `SqliteDatabaseLimits`. The kernel exports the first two; snapshot reexports its model. A SQLite-backed independent census checked those references against the actual manifest and found no remaining old umbrella references in the runtime. `repo limits` passed the changed compile unit. Rust compilation and browser acceptance remain pending the next managed owner.
