# Grid keyboard selection declaration

The schema for a World3d selection now declares the optional `keyboardSelection: grid` opt-in. The shared selection builder has an explicit Grid variant that preserves IDs and hover fields. Sourcing’s actual editor Grid and shared picture Grid, used by its viewer, now select that variant and retain the existing rows domain and object granularity. Other World3d producers remain opt-in.

The WGPU keyboard source no longer calls its nonexistent scene method. It parses the authored selection and optional presentation JSON, declining malformed inputs and either interactive=false. Its shared fixture test is in that source, but no live module inclusion or caller for this file was found in the current Rust tree; native mounting is therefore unproven. Rust producer and predicate tests were authored but were not compiled or run. The viewer test enables the existing artifact-app-testing feature only in dev dependencies.

The schema and the existing shared fixture passed the AJV independent validation test (6 assertions). Existing World3d keyboard fixture tests passed 3 tests and 31 assertions. No native build or GPU/browser run was started.
