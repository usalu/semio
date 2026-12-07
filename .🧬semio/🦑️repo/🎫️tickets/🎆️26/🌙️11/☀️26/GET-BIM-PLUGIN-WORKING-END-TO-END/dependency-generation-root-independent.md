# Root-independent dependency generations (2026-12-05)

Base dir: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/` (called `$DEP`).

## Design
1. **Content key** (`💾️storage/🟦️.ts`, new `javascriptDependencyContentKeyV1`): hashes recipe, toolchain, platform, arch, mode, scope, members and every input by its workspace-relative posix path and bytes. No absolute path enters the key, so every root with the same lock and manifests reaches one generation. A root-qualified or escaping path is refused.
2. **Neutral ready receipt**: `bindings.json` keeps its schema, but the `sourceDirectory` of each binding is rebased onto a virtual root `<store>/consumer/neutral` (`javascriptDependencySourceOwnerReadyReceiptV1`). The receipt describes only what the generation provides and is identical for every root, so the "ready semantics changed" comparisons hold across roots. Readers that need real links (`readJavascriptDependencySelectedReadyOwnerV1`, pointer observation in publication, retained-generation data, build parser witness) rebase with `resolveDependencyBindingsV1`.
3. **Consumer registry** (new `🔗️consumers/`, schema `🧬️schema/🔣️.json`, store dir `consumer/<id>.consumer.json`, declared as a partition role): one record per checkout or lane root with `{scope, generation, links}` rows. The producer registers before it publishes links (`produce` publish phase); rows are replaced per scope.
4. **Pins per consumer**: a live consumer pins the generation of each row and each generation its recorded links currently resolve into. A consumer whose root is gone is dead, pins nothing and its record is pruned by the collector and the admission collector. A record that cannot be proven well formed makes the registry unreadable and the collector refuses (nothing retired).
5. **Dead generations** (replaces the receipt-link rule): a ready, neutral generation that no registered consumer binds, while a registered consumer binds another of the same scope, is dead (pointer repointed, retired at once). Receipts of the older shape are never dead and never siblings.
6. **Older receipts are kept, never judged**: a ready generation whose receipt is not rooted at the neutral root counts as bound. Retire them by hand after the migration, see "Pending live steps".
7. **Stale-generation plan** (publication): an otherwise inactive generation pinned by a registered consumer is `active`, so one root's setup cannot retire another root's generation.
8. **Build serialization per store**: already true and now locked by a test. `acquireConcurrentLeaseV1("build", concurrentStoreIdentityV1(store.root))` names the lease by physical store, and roots over one machine state share the lease directory. The earlier claim "per workspace" was wrong for shared state (the `bindings` gate is per workspace on purpose). Budget 2 is image sizing, not concurrency; the exclusive lease allows one build at a time per store.

## Changed files (under `$DEP` unless noted)
- `💾️storage/🟦️.ts` (key function, neutral receipt, registration, admission collector, ready-owner comparison), `💾️storage/🧬️schema/📥️install.json` (`consumer` partition role), `💾️storage/🧹️retirement/📄️generation/🟦️.ts`
- `♻️collection/🟦️.ts` (`readDependencyBindingFactsV1`, registry-based bound/dead, consumer pruning)
- new `🔗️consumers/🟦️.ts`, `🔗️consumers/🧬️schema/🔣️.json`
- `../../💾️storage/🔒️enforcement/📦️budget/📥️opening/📤️publication/🟦️.ts`, `📚️library/🏗️build/🚀️bootstrap/🟦️.ts`
- Tests: new `🔗️consumers/🧪️tests/{🟦️.ts,🔣️.json,🐍️.py}`, `💾️storage/🧪️tests/🗝️content-key/{🟦️.ts,🔣️.json,🐍️.py}`; rewritten `♻️collection/🧪️tests/{🟦️.ts,💀️dead-roots.json,🐍️dead-roots.py}`; `🚦️concurrent/🧪️tests/🔀️store-identity/🟦️.ts` (+1 test); `🪞️adopt/🧪️tests/🟦️.ts` (key text assertion); `💾️storage/🧪️tests/🌱️seeded/🟦️.ts` (ports for the previous agent's collector change, which broke 2 tests).

## Tests (light only, bun with `--timeout 60000`)
collection 24/24, consumers 5/5, concurrent 20/20, content-key 2/2, seeded 4/4, singletons 8/8, adopt 8/8. Each new law has a fixture plus an independent Python oracle (pins, ids, neutral rebase, content key, dead generations), and the registry has real-symlink filesystem tests.
Not green, not caused by this change: retirement/generation "private selected reference owner" fails identically on HEAD publication (`lstat '/store'`); `💾️storage/🧪️tests/🟦️.ts` and `🚧️fence` fail on "Original parent Script process invocation required" (need the repo launcher); `👓️reading` was killed by the capacity guard (heavy, not run); the `🧪️tests/` bootstrap-batch Cargo test fails unrelated.

## Residual limits
- Walk receipts (`generation/<scopeKey>.*.receipt.json`) are still keyed by scope only, so roots sharing a store may alternate full walks. Correct, only slower; keying by consumer is the follow-up.
- A root that never runs the producer is never registered; its links stay safe only while another consumer binds the same generation.
- No end-to-end test of two real roots through the full producer (needs the heavy launcher); the pure key, receipt rebase and registry are covered.

## Pending live steps (NOT done, all store mutations)
The checkout `node_modules` links still point at old-shape generations, which the new collector keeps (bound by shape), so nothing was retired. After the critical native build ends: run the normal sync once (builds root-independent generations, registers the checkout, flips links), then remove the old-shape generations (those `j/<key>` whose `bindings.json` binds an absolute checkout path) and run `repo cache gc --area=dependencies`. Do not run any new-code sync or collection before the build ends.
