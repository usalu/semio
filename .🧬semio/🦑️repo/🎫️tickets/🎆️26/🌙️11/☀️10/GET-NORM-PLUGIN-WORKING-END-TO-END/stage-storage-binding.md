# Stage Storage Binding

The stage scheduler was declared outside the inner driver closure that defined `requireWriteHeadroom`; the live Materials run therefore raised a ReferenceError when its first stage started. A TypeScript syntax parse did not resolve identifier scope and could not detect this error.

The outer scheduler now calls a shared stage-entry function. The inner driver installs that function only after its storage scope is initialized; it owns the existing stage reservation and shared watcher and returns its cleanup. An explicit error covers a missing installation.

A focused declared-birth test ran the real driver against the existing fake Cargo: the fake component was linked and staged, then an actual describe stage entered and completed under the storage guard. One test passed with four assertions; the test emitted lease-order warnings from its temporary image. No Rust build was run. The separate managed jobs suite was canceled while waiting for a machine after its source snapshot completed.
