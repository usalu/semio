ready to land: /Users/ueli/semio-wave-sp/1201/L4/stage (gate check pending (train); no dependency, queued as L4)

# L4 (wave 1201): graph-derived play selection (worker-feedback-wave-10 row 10, play half)

Blocker: `dev`/`serve` of play launch the union activation of all 44 lanes; a landing-page or single-plugin change waits for unrelated activations. Existing building blocks: scoped play (`SEMIO_TECH_PLAY_SCOPE`, `serve-standards`, `playScopeTargets`, lane merge `readPlayActivation`, per-lane `framework-os-dev:activate-<lane>-react-prototype`).

## What the stage adds
- `🔨️modules/🎯️selection/` (new): schema `🧬️schema/🔣️.json` (Rules, Graph, Fixture), rules data `🔣️.json` (shellVariant forms, maxScopedVariants 6, ignored/shell/full prefixes), pure selector `selectPlayScopeV1(changed, graph, rules)`, adapters (porcelain/journal parsing, lane target name, bounded-parallel activation runner with cancel), corpus `🧫️fixtures/🔣️.json` (20 cases), independent Python oracle `🧪️tests/🐍️.py`, vitest `🧪️tests/🟦️.ts` (schema validation with Ajv, corpus, fakes for the runner).
- Rule: ignored (docs `.md`, tickets, caches, play tests) select nothing; the owner root of a component (longest root wins, nested narrows) selects the panes whose closure holds it; framework file outside a component, unknown path, or more than `maxScopedVariants` selects every pane; a play shell file selects only the smallest pane (`forms`).
- Scope may be a comma list: `playScopeTargets` unions names in pane order; `playScopeIdentity` files multi-name scopes as `selection-<digest12>` (receipt variants admit only dashed lowercase words); `readPlayActivation`, `playE2eServiceV1`, `🪧️brand.ts` PLAY_PANES filter handle the list.
- `script.ts`: `select [--changed <path...> | --journal <file>]` (default: `git status --porcelain=v1 -z`, read only) prints selection + activation targets as JSON; `serve-changed` runs `repo run <lane activation>` for the merged lanes only (2 at a time, abort on failure/cancel; full selection runs `activate-prototype`), then serves with the scope.
- `📋️project.json`: targets `select` and `serve-changed` (port 6033, bilingual dashboard text). README rows en/de. playscopes test gains the list case.

## Proof
- Ran: Python oracle on the corpus (20 cases, 0 mismatches); jsonschema validation of rules and corpus; the new vitest file in an isolated copy with node_modules link (28 tests pass); `tsc --noEmit` strict on the selection module (0 errors); `bun build --no-bundle` of the six edited/new TS files outside the module (ok).
- Never ran: `repo test-file` / stage-restricted typecheck of script.ts, runtime `🟦️.ts`, activation, e2e, brand.ts (load 60 > 45), the playscopes test, `repo run ...:select` / `serve-changed` on a real tree, the real graph adapter (planOf).
- Risks: plugin UI trees outside a component owner root (e.g. `✏️s/🔌️plugins/🧩️puzzle/🎯️targets/...`) fall to "unknown path = every pane" (conservative, not narrower); the edit journal format is one path per line (no replica journal exists in repo to read); os-mcp half of row 10 belongs to H448b.
