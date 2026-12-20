# Native Workspace Duplicate Preflight

`🗑️generated/native-after-archive-admission.err` reports four errors in `semio-os-mcp-workspace`: duplicate `retained_guest_results` module, duplicate `GuestInferenceSource` and `RetainedGuestInferences` imports, and duplicate `retained_guest_inferences` initializer field. The Cargo summary reports four previous errors. These are the assigned repair scope.

A read-only advisory scan for repeated complete `mod` and `use` declarations in the MCP Rust tree found no other confirmed duplicate in one scope. Other repeated lines inspected were in separate functions, test modules or nested modules; in particular, the root `HeadlessWorkspace` reexport and the `workspace` module's reexport are different scopes. This is a bounded textual scan, not a Rust parser or proof that later units compile.

At the Note log sample, `note-held-reconciled.err` reported graph inventory at 498 completed owner checks, 812 durable checkpoints, 1,543 owners admitted and 225,034 source observations. No terminal outcome or model publication was shown. No production files were changed.
