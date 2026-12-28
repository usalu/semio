# 🔒️ Plan: a source-cut build checks its material against the cut's contract, not the live tree's

## Rule
Component and host of one source carry the same version. A check stays as strict; only the source of the expected number becomes the cut being built.

## What happened
Cut `5bdd00d935c8` is channel 26. The live tree went to 27 at 17:31. The emitter built from the cut wrote a 26 descriptor; live tooling refused it:
`emitter/🟦️.ts:335` → `descriptor-emission/🟦️.ts:116` → `descriptor-pair/🟦️.ts:106 → 70 → 40 → 17`.

## Which code runs
| Phase | Code | Material | Consistent today |
| --- | --- | --- | --- |
| Component preparation (`playground/📸️prepared/🟦️.ts:156`, `components describe`) | live | cut | **no** |
| Activation publication (`📸️prepared/🟦️.ts:112`) | live | cut | to verify |
| Serve (`🛠️dev/🟦️.ts`, child whose implementation root is the captured overlay) | cut | cut | yes |

## Channel constants live preparation applies to cut material
Paths below `🧰️framework/🛍️products/💻️os/🔨️modules/`.
| # | Place | Constant |
| --- | --- | --- |
| 1 | `🔌️plugin/📇️registry/✅️catalog-verification/🧬️descriptor-pair/🟦️.ts:17` | `APP_CHANNEL_VERSION` |
| 2–7 | callers of place 1: `🖨️describe/🛂️descriptor-emission:116`, `🖨️describe/🧩️component-stage:99,119`, `🖨️describe/🏭️fresh-component:213`, `📦️model:88`, `🖨️describe/🧩️merge/🧩️core:32`, `📇️registry/…/📁️filesystem:26` | via place 1 |
| 8 | `🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/🏁️completion/👓️reading:147` → `📇️registry/🧬️schema/🟦️.ts:9,41` | `REGISTRY_HOST_APP_CHANNEL_VERSION` (schema `const`) |
| 9 | `🔌️plugin/📇️registry/🔎️discovery/🟦️.ts:284,408` | same, when projecting a cut's catalog |
| 10 | `🔌️plugin/🌐️browser-bundle/🏗️materialization/🌉️component-bridge-source/🟦️.ts:77` | `HOST_CHANNEL = ${APP_CHANNEL_VERSION}` is **written into the bridge** of a cut component |

Place 10 is worse than the refusal: with place 1 fixed alone, a 26 component gets a bridge that expects 27 and fails only in the browser.

`DOCUMENT_EXECUTION_PROTOCOL_APP_CHANNEL_VERSION_V1` (`🔨️modules/📇️directory/🧬️schema/📂️document-open/🟦️.ts:26`) and `BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION` (`🔨️modules/🌐️browser-bundle/🎯️action-handoff/🟦️.ts:19`) are used by the served host and store worker, which run from the overlay. Verify that no preparation step reaches them.

The channel number is not the only contract the live code applies. Descriptor field sets, the actor codec written into the bridge and the component header also come from live code. Already taken from the cut: the guest contract identity (`playground/🟦️.ts:460`).

## Decision
More than five places: not patched.

**Recommended: run component preparation with the cut's own tooling**, as serving already does. Capture the cut, materialize the overlay, then dispatch `boot-components` in the child whose implementation root is the overlay. Leases, caches, grants and committed descriptor pairs stay on the live root. All ten places and the unlisted contracts become consistent with no parameter threading. Cost: a fix to the build tooling no longer reaches a running cut; the cut has to be taken again, which is what "one source" means.

**Alternative (narrow):** one reader `contractOfSourceV1(sourceRoot)` returning the cut's channel version, passed as `expected` into places 1, 8, 9 and 10. Default stays the live constant for live builds. It covers the channel only; the next contract change breaks the same way.

## `components describe`
Its committed pair lands on the live root. A cut whose channel differs from live may be built and verified, but must not be landed: refuse the landing by name before the build starts, not after two hours.

## Test (language-agnostic vector, cut version ≠ live)
| Source built | Descriptor | Bridge host channel | Expected |
| --- | --- | --- | --- |
| cut 26, live 27 | 26 | 26 | accepted |
| cut 26, live 27 | 27 | — | refused |
| live 27 | 26 | — | refused |
| cut 26, live 27, `describe` landing | 26 | — | landing refused before the build |

The vector is checked by the TypeScript law and by a Python or SQLite reading of the same rows.

## Until then
Do not bump a contract version while a cut build runs, or take the cut after the bump is complete on both sides.
