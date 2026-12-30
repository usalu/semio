# Host registry AppDefinition initializer

The captured release source root was `/Users/ueli/.l/3f08/c/04d35605f908` (digest 04d35605f90871022cafa440034e0d7099936500360fb54ac61566d192adfc15). Its compiler reported E0063 at the host registry AppDefinition initializer, `🧰️framework/🛍️products/💻️os/🖥️host/🗂️registry/🦀️.rs:416`. The live file has one initializer of that type.

The existing AppDefinition source schema declares utility_groups as a defaulted BTreeMap. This embedded registration builds an app with no utilities; the initializer now supplies `utility_groups: Default::default()`, preserving that empty configuration. No compatibility path was added. Source contract check failed before the change (20261227T104221005Z-36274-2fo5b7) and passed afterward against an independent SQLite JSON empty-map oracle (20261227T104240921Z-36970-948zpy). This is not a Rust compiler or browser result; the authorized fresh release run must compile the corrected cut.
