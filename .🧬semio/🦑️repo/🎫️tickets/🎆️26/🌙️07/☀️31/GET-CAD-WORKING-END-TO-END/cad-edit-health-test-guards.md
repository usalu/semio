# Edit Health Test Guards

The g1-m11 report identified a stale-reexecution outcome union whose completed branch has no `code`. The nested-refusal law now explicitly requires `status` to be `yielded` before checking the full result and exact SQLite-derived exit code. This preserves and strengthens the existing behavior assertion.

The reported fleet-collect lines had already changed in the live tree when inspected: the signed cache-host check uses `expect<unknown>` and the owner-observation fixture checks use `expect<string>`. Bun `Expect` exposes `<T = unknown>(actual: T): Matchers<T>`, so these current explicit type arguments address the reported narrow-actual versus JSON-widened-expected mismatch; this audit did not edit that shared file.

The focused stale test passed 1 test / 2 assertions. The signed cache-host pickup and both owner-observation tests passed 3 tests / 19 assertions, using a ticket-generated temporary directory. Scoped diff check for the edited test passed. No full TypeScript check was run, so the remote edit-health report itself remains unverified.
