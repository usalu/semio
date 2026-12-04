# Serial Prototype Driver Draft

The draft changes React prototype boot planning to place the host first when selected and run one selected component per fully awaited driver invocation. Release, native, WGPU, and explicit fresh-host semantics remain unchanged. The existing loop waits for full driver completion, including final provenance, cleanup and publication; it forwards the existing invocation, control, cancellation and retention. No model or activation checks are weakened.

The fixture covers four selected components, a healthy omitted host, an explicit fresh host, empty selection and legacy grouped release planning. Ajv validates the language-neutral JSON and SQLite independently computes serial order. Run the existing suite through `repo test-file <playground>/🧮️passes/🧪️tests/🟦️.test.ts` after applying and reconciling the patch with the live files. Direct `componentPassPlanV1` checks for `sourcing`, `sourcing-module-slabs`, `sourcing-module-windows`, and `sourcing-module-beams` each returned exactly one Cargo pass and one package. Confirm all expected plugins through the real launcher. The fixture uses the four Sourcing plugin IDs. Runtime verification still needs the actual instance receipt and matching package bytes.

This draft only scopes the workaround to the observed route. It does not repair the underlying cross-pass roster race or prevent other processes from writing the same lane. Re-read all files immediately before application; the draft has not been applied or built.

Shared generated prerequisites are now run once before the awaited boot loop. The strategy is named explicitly. No proposed source path or ticket input path exceeds 256 characters when counted as Unicode characters; platform byte limits still need verification on actual target filesystems.

Revised patch passed `repo tools exec git -- apply --check` against the live tree. The in-memory candidate test passed with Bun: 1 test, 18 assertions, including Ajv schema validation and the SQLite oracle. The real launcher has not yet been verified.
