# Host current-view ownership

The browser actor command port authenticates an owning session but dispatches generic action or command arguments. It does not carry renderer-origin capture authority, so it is not used as a trusted camera ingress.

The ShellHost current-view owner adds a one-shot, revocable lease over the existing mounted viewport and control handoff. It requires a schema-validated singleton object/photo selection with a stable revision, and rechecks the owner, control identity, enabled state, destination, mounted shell, camera and viewport generation before synchronous handoff. A failed check permanently retires the lease. It is not yet mounted in production; the eventual caller must supply the actual live selection and a revision that changes on every selection transition. It must not infer authority from an action payload. WGPU still requires its own live source and equivalent checks.

The neutral JSON fixture was checked against the schema by Ajv, and jsdom mounted the shell and viewport for the ownership cases. Light Bun passed 11 tests with 52 assertions. No Rust, manifest, UI action or generic capture transport was changed.
