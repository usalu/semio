# Native core provenance for the authored site

`🔌️plugin/📦️reference/🟦️.ts` `PluginReferenceScript` is the current authored independent oracle. The declared diagnostic target `@semio-tech/framework-os-dev:plugin-reference` routes `plugin reference <plugin-id>`; its release invocation is `repo run @semio-tech/framework-os-dev:plugin-reference --configuration=release --source=live -- remodel` (do not launch it as part of this audit). It leases a model with `withComponentModelV1` and the corresponding browser-module group with `withRepositoryArtifactGroupV1` / `withRepositoryArtifactGroupTaskV1`, enumerates actual `.core*.wasm` files, streams their hashes, verifies the transpile receipt against the component receipt and raw model, checks the model/source receipts and live checkout, then rechecks both held products. Output is a JSON published reference containing `{cores:[{path,bytes,sha256}]}`.

The binding is established by `🌐️browser-bundle/🏗️materialization/🧾️transpile-receipt/🟦️.ts`: `admitTranspileReceiptV1` checks stripped-component input, stage keys and complete release optimization links; `selectedTranspileCoresV1` selects exact optimized core output rows and `verifyPublishedCoresV1` checks byte count and hash. Core selection must use the exact Remodel filename, not assume the first core. The published module directory is obtained from the catalog row and `builtPluginModulesRootIn(workspace, mode)`; the group artifact supplies its actual path and files. The reference command verifies at observation and prints only after its callbacks and leases have ended. It does not expose a long-lived core file lease to the ticket verifier. Its default module root also has no explicit source-cut parameter, so its successful live reference alone would not prove identity with pending snapshot `8e881107ecef`; demand matching authenticated producer/candidate identities and actual decoded hash rather than assume it. No matching current receipt was observed or fabricated.

For a no-duplicate held route, the existing owner API must call a consumer while model and browser artifact group leases remain live: adapt the body of `PluginReferenceScript` into a callback-backed reference reader, pass `join(artifact.path, selectedCore.path)` and its independently admitted SHA into the verifier, and call both artifact/model rechecks after it returns. The prepared/source-cut path already has `withPreparedBrowserCompletionsV1` / `withPreparedBrowserCompletionMemberV1` and a group `recheck`, but it requires a live prepared cut and invocation; do not substitute a historical or guessed private path. There is no existing CLI verified here that both spans the browser verification lifetime and establishes the pending snapshot binding, so no safe ready-to-run command is asserted. `📜️audit-remodel-local-site.ts` already streams the native file and candidate gzip into hashes without creating a decoded core copy, checks candidate and native twice, and `📜️verify-remodel-local-site.mjs` independently compares its expected SHA and repeats the audit after the browsers. Those comparisons do not themselves grant native provenance or hold a producer lease.

No build, browser, checkout mutation or artifact write ran during this audit.

## Native browser-site observation

The native `repo dev browser-site remodel release` owner now reports
`nativeCores` in the same JSON record as the staged site receipt. Each observation
contains plugin ID, file name, absolute native artifact path, byte count and the
digest of the selected optimized core. The local-site browser reader projects
these values only after the actual retained browser receipt, descriptor, raw
component identity and selected transpile core group agree. The distribution
scope rechecks the exact frozen source and held artifact group after Vite has
consumed the inputs. The CLI requires an observed group and then stages the
independently retained Vite output. The JSON rows are observations and do not
grant a lease after the owner exits.

The exact Remodel witness is the row with
`file === "semio_hub_remodel_component.core.wasm"` and the selected Remodel
plugin ID. Use its digest as `SEMIO_REMODEL_EXPECTED_CORE_SHA256` and its native
path as the independent verifier's third argument. The verifier still streams
the native file and decoded candidate and checks the expected hash before and
after the browser journeys, rejecting a missing or changed path. Actual output
from the governed native build is pending dependency admission. Focused
factory-evidence and release-route contract tests passed in
`20261228T110459556Z-69896-hd0zns`. This is not a recorded browser or
candidate success.

The actual ordinary browser reader fixture passed at 11:12 (one test, 15
assertions). It exercised a canonical semantic descriptor pair and the existing
optimized release receipt vector. SQLite independently checked selection for
foreign model/sources/digest and missing or duplicate cores. A relative browser
artifact root is refused. The accepted observation contains the exact held file
name, path, byte count and optimized SHA, with immutable observations.
