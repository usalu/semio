# Actor document binding test repair

The Bun runner stalls when the fixture constructs a `rejects.toThrow` matcher while the underlying promise waits on a release that appears later in the same test. Both deferred rejection cases now attach a plain rejection observer and perform assertions after releasing the promise. A standalone binding probe confirmed successful bind and duplicate-receipt refusal both retire correctly; production binding was unchanged.

The full suite also exposed a stale neutral hot-message ceiling (262144 vs the current 67108864-byte shared Rust/TypeScript edit ceiling) and a reserved-job mock missing its required captured activation and unsolicited-effect sink. The fixture now tracks the authoritative ceiling, passes the activation and checks that no unsolicited effects are emitted. The encoder already checks total encoded record length, and Rust uses the same limit.

Verification: `repo tools exec --light bun -- test ./🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/📡️actor-backbone/🟦️.ts --timeout 10000` run `20261231T182550927Z-1876-n9xa16`: 11 passed, 0 failed, 201 assertions. The focused previously hanging test also passed run `20261231T182434788Z-97082-tiysjm`.
