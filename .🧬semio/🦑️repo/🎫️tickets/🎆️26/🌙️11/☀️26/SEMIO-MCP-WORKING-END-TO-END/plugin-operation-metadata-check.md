# Plugin operation metadata check

The existing ticket cached-native checker ran through `repo tools exec --light` on the current `semio-plugin-operation` crate root and manifest. It completed exit 0 with four warnings, including `retirement_work_demand` currently unused. The resolved retained fingerprint was `de320e302f72dad5`; the newer apparent Build44 directory `52f393553018e3d9` had an empty fingerprint directory, so the checker did not select it. No Cargo build or dependency reconstruction was performed. The log is `🗑️generated/check-plugin-operation-metadata.log`.

This proves that the current operation crate typechecks against the checker's coherent retained dependency graph. It does not establish downstream preview/quote integration, fresh Build44 identity, behavioral tests or a complete native build.
