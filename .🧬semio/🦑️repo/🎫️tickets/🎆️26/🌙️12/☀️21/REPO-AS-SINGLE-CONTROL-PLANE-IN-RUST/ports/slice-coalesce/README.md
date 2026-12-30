# 🧺️ Parallel `repo run` calls share one graph worker again

**Verdict: product fault.** `buildInvocationGraphSelectionV1` answers `run p:t` with `{kind:"closure"}` (since #773). The slice pool only merges `{kind:"tasks"}` and only gathers for that kind, so `run` calls of different tasks each started their own worker and took their own booking. Calls of the same task still joined.

a) Missing: union and cover of closure selections; the gather wait for them.
b) Cut: `1-closure-coalesce.patch`: `🧺️coalesce/🟦️.ts` merges closure roots (bounded) and lets a closure read serve a subset; the pool gathers for closures; 4 union and 3 cover rows plus one set-arithmetic law; the two expected selections in `🧺️slice-coalesce/🔣️.json` are closures.
c) Before / after (bun test, overlay in a sandbox): `🧺️slice-coalesce` 5/3 → 8/0; `🧺️coalesce` with the new tests against live 3/1 → 4/0.

Not run: type check, a real parallel `repo run`, no Rust twin (the pool is TypeScript only).

`sh apply.sh` checks, `sh apply.sh --apply` writes. A running service keeps the old code until it reloads.
