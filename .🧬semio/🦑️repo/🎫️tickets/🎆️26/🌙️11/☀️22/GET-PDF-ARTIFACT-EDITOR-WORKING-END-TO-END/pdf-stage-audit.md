# PDF staging audit

Immutable runtime source: /Users/ueli/.lv/o/3f08/o-16ffb2e12af8/w.

- Driver stages (💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts:276–283, 294): factory shards record members in memory; group publication revalidates the roster and requires each member. After compile returns, completeFactories publishes each complete group before returning its outcome. If compile throws, this point is not reached; if it returns a failed outcome, a complete PDF group may publish despite a sibling failure. Actual publication was not verified.
- Independent ordinary completion is enabled for sourcing or a single pass, single package, no jobs or dependencies (driver-stages/📸️plan/🏁️completion/🟦️.ts:26–29).
- Prepared playground checks the overall outcome before activation and serving (🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/📸️prepared/🟦️.ts:81). Thus group publication does not itself advance that failed launch to browser serving.
- Exact retained cold route: repo dev playground stdio-pdf-1-7 react prototype --serve-existing --source-cut=<digest>, with source-cut last. Successor validates held source and overlay, exact boot completion group and host, rechecks through authenticated readiness, and demands a clean terminal (🎮️playground/🤝️successor/🟦️.ts:17–39; 🌱️birth/📨️playground-request/🟦️.ts:10–31). It requires complete matching proof; artifact counts alone are insufficient. Preserve source digest, emitter pin, receipts, and held identity; do not manufacture or relax proof.
