# Root Lock Reconciliation

The standalone boot-components run encountered a root Cargo lock refresh refusal. The root lock lacked the declared `semio-framework-replica-engine-refresh` dependency for both replica-join and replica-verify verb packages. An offline workspace update added exactly those two edges. Comparison against the immediately preceding lock showed no other byte changes and no changes to any of its 2,020 package name, source and version pairs. The temporary comparison copy was removed.

`repo limits Cargo.toml` now passes. The previously checked Process3D, Hub, framework and extension lock consistency results remain separate. The membership healer also scans workspace membership before it refreshes locks. This limits check does not establish that the current boot invocation has no membership findings or that the compiler-ingress custody refusal is repaired.
