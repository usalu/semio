# Hub Owner Relative Import Census

A read-only conservative regex traversal from `📜️script.ts` followed relative static imports, reexports and literal dynamic imports through 3,247 production TS/JS files, excluding tests and external aliases. It reported eleven raw unresolved strings, of which several are examples or generated-source text. The following were confirmed actual import syntax at inspection time:

- Repo CAS command imports missing `🗄️cas/🧊️volume/🗜️compact/🟦️.ts` for `compactCasVolumeV1`.
- Repo Cargo admission imports missing `🏗️build/🌡️host-capacity/🧲️inheritance/🟦️.ts` for `inheritedBuildCapacityEnvironmentV1`.
- Native image kick imports missing `🍎️image/♻️reclaim/🧰️support/🟦️.ts`. All three requested symbols are exported by neighboring `♻️reclaim/🟦️.ts`; no direct kick import was seen there, though transitive cycles were not checked.
- Repo remote sidecar cache has literal dynamic imports of missing CAS volume `🚪️gate/🟦️.ts` and `🗜️compact/🟦️.ts`.

No definitions for the CAS compact, CAS gate or capacity inheritance exports were found in the bounded repo-library and process production subtree. Traversal shows reachability in the source import graph, not execution on this Hub route. It does not validate named exports or computed and aliased imports, and source may change concurrently. No builds or product edits were made.

## Later Checkpoint

At 00:12 Berlin on December 17, the same conservative relative traversal visited 3,235 files. New genuine static missing paths relative to the earlier scan were directory `🤲️shared-read/🟦️.ts` (four invocation/graph callers), sealed promotion `🛟️last-proven/🟦️.ts`, and fleet collection `🏗️build-outputs/🟦️.ts`. Reset's `♻️reset/🟦️.ts:33` also has genuine missing dynamic `🔗️users` and `🤲️producer` imports; the latter is conditional on products reset. Previous dynamic CAS gate and compact imports remained missing. Generated source and example strings were not counted as concrete gaps. This is regex with manual checks of reported syntax, not an AST or proof the branches execute.

At this checkpoint a bounded production TS search across repo library and native storage found no definition or call of `casVolumeImageV1`; it did not establish a moved owner. Concurrent edits may change the result.
