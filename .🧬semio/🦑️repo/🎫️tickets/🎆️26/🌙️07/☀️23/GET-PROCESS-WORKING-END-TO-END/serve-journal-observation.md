# Serve Journal Observation

The native installer compile reported 16 private-field errors in serve status, wait and logs. The journal's `Record` owns its serialized state privately; the command module and its logs child had continued to read fields directly. The journal now exposes read-only parent-visible observation methods, and those consumers use them. The journal retains sole mutation and serialization ownership. A native journal test compares observations with the serialized neutral record, but was not compiled in this focused work.

A lightweight source-contract test checked all eight observation methods and all consumer accesses using SQLite and passed one test with 16 assertions. The existing TypeScript serve projection test could not load because the current TypeScript serve module does not export `classifyServeLineV1`; no result from that unrelated suite is claimed. No native build was started.

## TypeScript fixture follow-up

The missing `classifyServeLineV1` and `projectServeEventsV1` were stale test names, not missing production exports. The facade already exports the canonical `serveClassifyLineV1` and `foldServeEventsV1` from its core. The test now uses their current return values and facts argument without adding aliases. The existing language-neutral output and journal scenarios, including their SQLite first-ready oracle, passed 2 focused tests with 42 assertions. No source export or live service was changed.
