# Workshop Stock-Limit Dispatch

The Process3D workshop law failed before reaching capability validation: its intentional wood stock-limit refusal was sent to `dispatch_fixture_action` with the key `addStep`, which the registry declares as a command. The returned fault was `interactive-job.unknown-key`, not the expected `process3d.capability.stock-limit`.

The test now issues the initiating event and uses the same addressed `dispatch_fixture_command` path as the existing `settled_action` harness. The actual stock-limit fault, unchanged step count and subsequent correctly sized successful placement are still required. No product or shared fixture helper was changed.

A lightweight source-contract check confirmed the command path and preserved assertions. The actual mounted integration test remains unrun and must be rerun when the shared Cargo target is available.
