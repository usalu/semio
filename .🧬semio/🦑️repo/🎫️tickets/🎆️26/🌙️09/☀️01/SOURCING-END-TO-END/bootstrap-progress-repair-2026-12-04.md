# Playground Bootstrap Progress Repair

The normal playground bootstrap now reports `playground:catalog-projection` before importing the session module and reading the projection, `playground:session-validation` before retained-session validation, and `playground:session-staging` only when staging is required. Each boundary awaits the existing `advanceScriptInvocation`, which checks the caller’s deadline and abort signal, publishes progress, yields, and checks again. The existing projection, receipt, lease, selection, and staging decisions are unchanged. These boundaries do not interrupt synchronous filesystem traversal already in progress.

The language-neutral `bootstrap-progress.json` fixture specifies the expected order. The registry discovery test uses the independent TypeScript parser to examine the actual serve function and require awaited progress calls in that order. The ticket-local `bootstrap-progress-check.mjs` runs the same independent parser check under Node: it failed before the change with the three progress calls missing, and passed afterward.

`repo test-file` for the registry discovery suite was stopped because its edit-health gate waited for unrelated broken edits from another machine; the full suite was not run. No live playground process was modified or restarted.
