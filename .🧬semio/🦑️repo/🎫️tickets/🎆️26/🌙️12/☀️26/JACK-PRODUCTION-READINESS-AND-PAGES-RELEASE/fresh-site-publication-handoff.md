# Fresh Jack site publication

The build holds a scoped Vite artifact reader while compiling and then returns. The command previously reacquired the fixed variant path afterward. A second publisher could replace that path after the first command released its writer, so its later reader could accept a different output under the same owner name. The site session and artifact scopes also had separate lifetimes. See [source binding audit](site-source-binding-audit.md).

The `kv` stage adds an optional awaited output consumer at the Vite owner. It runs only after input validation and artifact publication succeed and before releasing the existing writer shard. It uses the same held products store, with the canonical artifact reader and compiler control. The added consumer is bracketed by the production input recheck. Existing Vite callers keep the same returned output path. The static-site caller integration is a separate stage.

The neutral event vectors use SQLite as the event-order oracle. The red case in `20261228T043321372Z-82468-u11uy6` reproduced the missing consumer. After the stage change `20261228T043403647Z-87751-x4fcuw` passed the success and validation, publication and consumption failure cases with 12 assertions. The formal Repo stage test was started with the new test and the existing Vite resource-acquisition tests. No production Vite compilation ran for this change.

Formal Repo `20261228T043545249Z-149-5ay7x1` passed the new result-order law and all three existing Vite resource-acquisition tests.
