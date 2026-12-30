# Hub lock: original typing dependency

The `semio-plugin-instance-original-typing` manifest declares the existing local `semio-plugin-tool-machine` package, but its Hub lock dependency list did not contain it. Added that one dependency to the existing `semio-plugin-instance-original-typing` package row in `🌎️hub/Cargo.lock`; the target package already had a lock entry, so no unrelated rows were changed.

`repo limits` passed against the current `semio-tender-native` manifest at `🌎️hub/🧩️compositions/📑️tender/📦️packages/🦀️rust/Cargo.toml` (nothing near or over). It also passed against the Tender component, reporting 3,623 of 4,000 active lines. No Cargo compilation or full locked dependency metadata was run.
