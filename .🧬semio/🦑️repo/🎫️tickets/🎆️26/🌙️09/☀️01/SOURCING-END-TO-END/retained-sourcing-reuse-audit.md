# Retained Sourcing Reuse

## Implementation and correction

The earlier audit below incorrectly inferred that an unpinned Sourcing demand meant that producer completions must contain null emitter pins. The component driver actually calls `ensureFreshPinnedDescriptorEmitterV1` when no pin is supplied. All four actual retained completions for cut `9438d850694f5508b7a218bc68de92c005b426385d3533487465db49cd4ac1c9` carry the same non-null pin. Reuse now requires a shared non-null pin and the existing completion reader binds each pin to its retained model. Subsequent demand keeps the normal undefined explicit pin and resolves the source-checked emitter itself.

The explicit retained React Sourcing route attempts reuse after cut/overlay/Cargo proof and before the normal compiler pipeline. It requires the existing activation receipt, complete catalog selection, held completion/model/browser group, native support and installed extension artifacts, native retained font and unchanged source facts. It compares all extension metadata and transformed JavaScript bytes with the held browser member and compares non-JavaScript held byte digests. It compares the freshly computed activation with the prior receipt while the group is retained. The existing activation collection writes its normal freshness indices during this check. On a match, the route emits the bilingual verified-reuse progress event and serves with the existing proof and ordinary demand; absent markers or stale facts/receipt fall back to the normal build, while integrity failures and cancellation propagate.

Changed source paths:

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/📸️prepared/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📖️texts/🔣️.json`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/📸️prepared/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/🏁️completion/👓️reading/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/📸️prepared/🧪️tests/retained-reuse.json` and `retained-reuse.test.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/🏁️completion/🧪️tests/completion-group.json` and `completion-group.test.ts`

The bounded `repo tools exec --light bun -- test` run passed the reuse fixture, existing Sourcing activation fixture, and completion-group fixture: 3 tests and 114 assertions. The fixture uses Ajv and SQLite as independent validators. A repo test-file snapshot of the pre-final existing activation and completion tests also passed, but the live tree changed after its snapshot. Two repo MCP typecheck attempts timed out after 300 seconds while waiting for capacity; typecheck remains unverified. A real launch is being coordinated separately.

## Earlier Audit (Superseded)


The retained explicit-digest launch currently seals a new authenticated cut and Cargo plan and then runs support, the boot component driver, fonts and activation. No production change was made: the existing activation publisher is not a safe positive reuse probe with a bounded fallback.

## Evidence

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/📸️prepared/🟦️.ts` performs the unconditional work at lines 68–82 and opens the authenticated demand service at lines 90–96.
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🛠️emitter/📋️contract/🟦️.ts` selects a prepared emitter only for generation3d and stdio-xlsx. Sourcing receives an undefined emitter pin in demand; reuse must verify the completions are consistent with that choice.
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/🏁️completion/👓️reading/🟦️.ts` authenticates model, browser bytes, completion, target and cut, but compares each recorded emitter only with its own model. It does not expose a group-wide required emitter selection. It throws ordinary errors for missing, stale and invalid artifacts, alongside other errors.
- `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/📸️prepared/🟦️.ts` checks the Sourcing roster and source verdicts, computes current support/font and component hashes, and publishes extension artifacts before publishing the activation receipt. It is an effectful operation, not a read-only readiness check; it computes a new receipt rather than requiring the previous receipt to match those bytes. Therefore success alone does not establish support freshness relative to the prior published activation.
- `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🔖️identity/🟦️.ts` provides an artifact-to-receipt comparison helper, but the prepared publisher does not call it before republishing.

## Required implementation boundary

Add a read-only, cut-bound retained readiness operation that acquires the complete artifact group, proves every completion has the expected absent emitter, proves the old activation identity and actual support/font bytes agree, and returns a typed unavailable result only for specifically recognized missing or stale publications. Propagate cancellation, authority failures, malformed artifacts, and arbitrary I/O errors. Keep the custody/recheck alive through the decision or perform a fresh held verification before effects. Then skip component build only on positive readiness, retain normal demand authorization and emitter selection, and exercise positive, missing, stale, changed, cancellation and non-Sourcing cases with a language-independent fixture and independent oracle. The support publisher can remain on the normal route unless its own cut-qualified freshness can be proven. A catch-all around the existing activation publisher would both swallow errors and risk falling back after partial publication.

## Verification

Read-only source inspection only. No tests were run and no compiler or browser launch was started for this audit.
