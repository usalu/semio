# MCP Stage Capacity Frame Fix

The native staging gate held a retained exclusive grant while the compiler inherited the resident service grant. The root invocation capacity frame overrode the staging environment when projecting the Cargo child.

The staging capacity helper now binds the admitted handle environment to the actual invocation scope, and the dev route supplies its invocation. The scope restores the preceding frame on success and failure. Exclusive admission, cancellation, and grant release remain with the existing gate.

The language-neutral fixture `invocation-capacity.json` and focused test exercise a contained child, root/stage grant selection, restoration, and failure. The pre-existing warden assertion was updated to its current five-argument signature.

Managed red run `20261213T130305432Z-37210-gq0044` produced expected stage versus resident mismatch. The same run found the stale warden test signature. A post-fix managed test encountered a concurrent implementation promotion and was cancelled before it proceeded. With the owning agent authorizing the registered light route, `repo tools exec --light bun -- test ./🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📡️stdio/🎟️capacity/🧪️tests/🟦️.ts` passed 4 tests and 16 assertions in run `20261213T130636728Z-39681-1kete9`.

The currently running MCP process cannot adopt this change. A fresh normal route still requires an appropriate sealed implementation and is blocked by the separately reported delete-breaker missing export. No manual promotion or restart was performed.

## Staging harness follow-up

The isolated staging suite initially reported 30 pass and 6 fail in run `20261213T130851081Z-41097-worobf`: four extracted launcher cases lacked the no-catalog companion port, the snapshot producer lacked a checkout authority port, and the dev route asserted the superseded uncomposed signal. The test harness now provides an explicit no-catalog port, checks the composed active signal and scoped invocation, and exercises rejection of mismatched checkout and build mode. No production policy was weakened.

The registered light Bun route passed 36 tests and 464 assertions in run `20261213T131123394Z-42915-m2kpoq`. No compilation or Hub restart was performed.
