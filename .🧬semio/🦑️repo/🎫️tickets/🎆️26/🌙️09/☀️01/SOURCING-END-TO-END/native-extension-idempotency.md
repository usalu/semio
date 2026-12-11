# Native Extension Installation Idempotency

The native and TypeScript extension stores now reuse an existing receipt for the same package after checking ownership and the installed materialization. A missing or altered component, metadata, or module fails the install rather than silently accepting a damaged installation. Different package bytes continue through the update path with a fresh timestamp. Native installs also refuse a directory owned by a different extension and reject symlinked installed files.

The preexisting native end-to-end law exposed different timestamps for the same file installed by path and file URL. Added native and TypeScript regressions cover receipt reuse, changed-package replacement, and corruption; the native regression also covers ownership and a non-emitted watch marker on a no-op. The browser store previously always rematerialized and refreshed the receipt, so it was changed to match the requested shared behavior.

Validation: the pre-change native suite recorded the failing path/file URL assertion. The coordinating agent is running the consolidated warm Rust suite; the focused managed Bun regression passed (1 test, 10 assertions). The broader TypeScript Vitest file did not execute: its repo inventory loader failed to resolve a blob: module (1 failed suite, 0 tests). The focused test and Vitest config are retained in this ticket.

## Chromium OPFS Check

No Chromium OPFS test was run: the actual `createExtensionStore` imports `node:fs` and uses synchronous host filesystem paths, while the WGPU browser door forwards extension operations over HTTP to the server-mounted `semioExtensionStoreVitePlugin`. The extension store subtree contains no OPFS or `navigator.storage` implementation. A Chromium-only OPFS fixture would exercise a different filesystem implementation, not the actual store, and cannot substantiate the requested claim. The earlier focused managed Bun run exercised the actual store on the host filesystem (1 test, 10 assertions). The broader Vitest attempt is separately blocked at import by the inventory loader blob URL resolution failure.
