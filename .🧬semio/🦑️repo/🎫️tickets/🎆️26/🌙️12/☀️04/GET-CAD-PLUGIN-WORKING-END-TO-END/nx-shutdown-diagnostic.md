# Nx daemon shutdown diagnostic

The patched Nx shutdown invokes beginNxDaemonShutdownV1 before its cleanup try block. A missing live daemon service rejects the async shutdown promise without an owned terminal rejection handler; Bun reports the uncaught error with excerpts from the one-line minified authorizer bundle. The failure does not prove that the absent service should be authorized.

The authored Nx patch now catches terminal shutdown failures, prints a bounded single-line diagnostic including up to three aggregate causes, and exits nonzero. The original owner check and cleanup custody remain unchanged; errors are not treated as successful shutdown.

The actual authored patch applied to the installed Nx baseline. Its exact patched performShutdown executed in a Node VM with missing service and a 10,000-character message: one 536-character line, original error text visible, exit 1. SQLite independently confirmed the bound. The existing failure test was updated and a neutral diagnostic fixture and Bun regression were added; no managed test was run and no live process was changed.
