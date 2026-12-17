# Host Shape

The Host schema required an image counter that the active sampler no longer emits. Removed the field from the closed schema and removed the Warden's synthetic counter workaround. Updated Warden sampling tests and the Rust and TypeScript elastic fixtures to the active shape.

The existing neutral sampling fixtures failed the Ajv schema check before the change. Afterward the sampling and Warden sampling suites passed: 20 tests, 159 assertions. These include the independent Ajv and native validation of sampled hosts and rejection of unknown fields. No Rust build was run.
