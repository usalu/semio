# Remote Operation CAS 401 Method

The HTTP content owner already assigns `HEAD`, `GET` or `PUT` to the corresponding refusal, but it previously retained the method only in its Error message. The remote-operation wrapper uses the structured refusal `{address,reason}` to reconstruct the bilingual Fault and discarded that message. The staged change retains the fixed method in the internal refusal only for 401 CAS addresses and selects new English/German message keys in the existing remote-operation schema. The existing closed Fault wire shape, status mapping, authentication, retries, worker selection and fallback are unchanged. Non-401 CAS and 401 action-cache refusals keep the existing message. No response body or credential is included in 401 output.

Credential class is intentionally not claimed: `httpRemoteExecutionContentV1` accepts an injected `fetch`, and the actual offload path can use `remoteCacheFetchV1`, whose transport independently selects or signs credentials. `options.token` presence alone cannot establish the request's effective credential class. Accurately reporting it requires a nonsecret selection-class signal from that transport; this patch does not change or inspect credentials and performed no remote request.

## Validation

Hash-guarded Bun source-loader overlay ran the real content and remote-operation modules plus the modified bilingual schema without changing live files. The expected red control `20261210T063920899Z-59224-zb1124` failed the HEAD method assertion against the exact preimages; green `20261210T063925031Z-60540-p8lrqk` passed HEAD, GET, PUT for CAS 401, and unchanged CAS 503 and action-cache 401. The neutral `cas-401-method-fixture.json` was compared with independent SQLite outcome logic; AJV validated each existing closed Fault. No real network request was issued: the transport returned fixture Responses.

The exact added registered test hunk, overlaid into the current registered `cas-recovery.test.ts`, passed focused `20261210T063956493Z-67218-xmrwxv`; its whole light suite passed 8/8 in `20261210T064008955Z-70544-l5sj7h`, including existing recovery, 507, stream, CLI and 503 cases. Both ran `repo tools exec --light bun -- test` with the ticket preload; they did not use the normal suite runner or perform a typecheck. The preload verifies every changed existing source's preimage and staged postimage, and redirects only the new fixture path. Two earlier overlay harness setup attempts failed before test execution due Bun onLoad behavior and were corrected; they are not red evidence.

Read-only `repo tools exec --light git -- apply --check` passed `20261210T064026048Z-74480-u8w64c`. No production files were modified. Recheck all preimages immediately before applying. The language messages are the schema-owned surface consumed by native callers through the unchanged closed Fault; this is not a separate Rust client implementation or a full project build.

## Existing target fingerprints

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🗄️content/🟦️.ts`: pre `30e6bb3259ca429806ecd0d4a779a053e1cd5f559a49b8b1146e306fd44221f7`, post `dee3106821896fe1b6764a0bdf9acdb2780a23e184f17e5a7338c6f3c2ff2c39`.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🔌️client/🟦️.ts`: pre `4fd5c8ac0598491fb1c98b8eaf6481e62be02cb12426ac78f74fff6aedef7eed`, post `567baf392db1c9b9ca23c1a9d121fdea8741de9b0e86a13784f5864424982fe9`.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧬️schema/🔣️.json`: pre `ab799235880de821e2ac62abdf5fa6f010b1742cdbbea8212d6b36a1566520cc`, post `02add0708d67c996952834735b2294ca7e39b7501e048c4624dc5a6857182e80`.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧪️tests/cas-recovery.test.ts`: pre `fb6d7d95b49d38bfbc4ba8e0f8796c671b2b16aa4b108095959d58692dcb6d75`, post `be757644d41b8665345bf6bf20547ac305d5549281cb427502338ae31cbc8da4`.

The new neutral fixture target `🛰️remote-operation/🧪️tests/content-http-method.json` is created from `cas-401-method-fixture.json`, SHA-256 `62562ecc7394570e6212983467b292cadb9b146002361de8cdbdd525d753f2fa`.

## Ticket input fingerprints

- `cas-401-method-stage.patch`: `a99c12a6a3cdcb84931c18b586dafe936dcae4bec19d8355b82e0800b6c4fdc7`
- `cas-401-method-fixture.json`: `62562ecc7394570e6212983467b292cadb9b146002361de8cdbdd525d753f2fa`
- `cas-401-overlay-spec.json`: `5ac7d86b15c0c4f7736d8f670b3baca89308fb381df1e30fc0b671709fcde901`
- `cas-401-method-hashes.json`: `dc15829289bd8a1f69fd94d550179260200f9abf17ee97b3d7b93b467ca26d8d`
- `cas-401-overlay-test.ts`: `3c555410e1be3f34ab99fcd8427e453465b8e2781c5179235273f0f5b42318ed`
- `cas-401-bun-preload.ts`: `b0750dc7b0c3ab44587e501198e2e8f62d4b7907819199d54e55aba8d66976f6`

## Production adoption at 06:43 UTC

The exact patch `a99c12a6a3cdcb84931c18b586dafe936dcae4bec19d8355b82e0800b6c4fdc7` was independently reconstructed from the current targeted preimages in `20261210T064342195Z-49478-45dvsm` and applied without a Git mutation in `20261210T064356887Z-55738-w18jyl`. All five expected postimages were rehashed. The patch changes none of the active native replay's 32 required pins. The browser and registered Stdio replays use their own already-held source.

The live recovery and content-retry suites passed 21 tests and 849 assertions in `20261210T064418587Z-64796-fjxhcg`, including both languages for CAS HEAD, GET, and PUT on 401. The first combined run omitted the existing test artifact-directory environment and failed only the log fixture setup. Supplying the ticket's generated artifact path corrected that invocation. The injected transport owns credential selection, so the change does not report a credential class or alter the underlying authentication. The active installed tool generation was not replaced. No new remote request was made after adoption.
