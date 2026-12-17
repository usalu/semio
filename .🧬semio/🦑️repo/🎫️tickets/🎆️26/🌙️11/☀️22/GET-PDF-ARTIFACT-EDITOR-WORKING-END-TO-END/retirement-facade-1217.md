# Native retirement facade

Local repo bootstrap `20261216T224702311Z-32627-72v84n` reported E0433 in `semio-framework-job-context-step` for the undeclared `semio_framework_value_native_decoding_retirement` path. The decoder owns the type and reexports it through `semio_framework_value_native_owned::native_decoding`, the same facade already used by the sibling owned context. The caller now uses that existing facade. No Cargo dependency or workspace membership was added.

The SQLite-backed ticket structural check failed before the correction in `20261216T231031345Z-120-qpjt4a` and passed in `20261216T231049174Z-2093-i3r3qn`. It confirms the source path and existing manifest edge but does not compile Rust. The managed runner served a stored build generation because a separate live `casVolumeImageV1` export was missing.
