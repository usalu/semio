# Browser boot: `original-turn.native-return-refused: authority (invalid-value)`

## 1. Cause

- Message producer: `nativeRefusalError` in the generated guest bridge (`🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🌉️component-bridge-source/🟦️.ts`, lines ~132/187/293/298). It only relabels a refusal the guest component itself returned: tag `authority`, value `invalid-value` is the `actor-authority-refusal` enum of `🔌️plugin/🧬️schema/📜️reactor.wit`. So the refusal is produced by the old guest wasm (the Rust `retained-turn` / `job context` code compiled into it) judging what the newer host sent or expects as invalid. It is the guest bridge relaying the guest's verdict, not a host-side check.
- Contract split (probe `browser-authority-refusal-probe.ts`, real receipt of `.cache/b/p/m/browser/prototype/modules/🏬️bim`): of the 308 changed sources, 52 are host-guest contract sources (`🎭️actor`, `🧵️job`, `🔌️plugin/🖥️host` roots). They include `🎭️actor/🎟️retained-turn/📤️receipt/🦀️.rs` (SAC3 fixed receipt header, `InputFailure` gained `refusal`), `🎟️context/🦀️.rs`, `🎟️context/📦️return/🦀️.rs`, `🎭️actor/💼️job/📨️publication/*`, and 25+ `🧵️job/⏱️context/*` and `👷️worker/*` files. This is the same class as the native editor fault (`native-editor-fault.md`): the guest wasm was compiled against other turn/return contract sources than the live host runs. I did not rebuild, so which single edit makes the old guest answer `invalid-value` is not isolated; the retained-turn receipt and context-return files are the prime suspects.

## 2. Fix

One shared contract identity, used by browser activation and native serve:

- New schema-first module `🔌️plugin/🖨️describe/🏷️component-receipt/🤝️host-guest-contract/` (`🧬️schema/🔣️.json`: contract roots, path pattern, subject cap, en/de text; `🟦️.ts`: `isHostGuestContractPathV1`, `hostGuestContractSubjectsV1`, `hostGuestContractNoticeV1`; tests with JSON vectors, Python oracle).
- Component source verdict (`🌳️sources`, schema + code): a `stale` verdict now carries `contractChangedCount` and `contractChanged` (first 5 sorted contract paths), counted over every changed row, not only the first 8 listed.
- Activation (`🧑‍💻dev/♻️activation/🟦️.ts`, `preparedComponentVerdict`): a stale module with `contractChangedCount > 0` is verdict `incompatible` under every `SEMIO_DEV_STALE_COMPONENT_POLICY`; `serve` only forgives non-contract staleness. Text: `incompatible with the current host contract: 52 host-guest contract file(s) changed since the build, first <path>`; the existing `[excluded] ... — run: repo run @semio-tech/framework-os-dev:activate-bim-react-prototype` report line supplies the rebuild command, and a host component refusal throws it with the same detail.
- `🔁️host-stale`: `incompatible` is retry-eligible exactly like `stale` (`eligibleVerdicts` in its schema), so a build that raced a contract edit still rebuilds and retries; messages name the real kind.
- Native `--serve-existing` (`🚀️serve-existing`): its private roots/pattern/cap moved out of its schema; it now imports the shared predicate and cap (renderer-time rule unchanged).
- Real BIM receipt now yields `kind: incompatible` with the 52-file detail under `serve` (probe output).

Tests (light, all pass): `🌳️sources` 14, `🤝️host-guest-contract` 3, staging-root + serve-existing 65 + 4, host-stale 3, vite recovery 2.

## 3. Limits and follow-up

- The browser host is live TypeScript; source rows recorded by a build are only Rust and Cargo files, so a host-side-only TS contract change (e.g. `request-transport`) is invisible to this check. Exactness needs the component build to record an explicit host-guest contract digest (hash of contract rows plus the TS wire-contract files) in the receipt, compared against the host's current digest; deliberately not added here because it changes the Rust receipt writer, which cannot be built now.
- Any edit under the contract roots now refuses a stale guest (cost: one rebuild), including edits that do not change the wire; that is the price of not having the digest.
- No dev-server restart was done; rerun `repo run @semio-tech/framework-os-dev:activate-bim-react-prototype` (without `--exclude-dependencies`) to rebuild BIM.
