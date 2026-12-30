# Scoped WGPU trusted module Hub proxy

The schema-owned dedicated mount is /_semio/wgpu-trusted-module-hub; the shared policy also supplies the existing unscoped mount and trusted catalog route. The proxy accepts only GET under the dedicated trusted module route from its fixed UI origin, rejects queries/fragments/noncanonical encoding, and never forwards request credentials or arbitrary headers. A validated live Hub index is filtered to issued plugin IDs. A bundle must match an allowed entry, its exact byte length and content hash, and the canonical manifest validator binds its plugin/package/component/descriptor/receipt provenance. Files must be exactly named by that manifest and pass both existing digest checks. The index is reread before response; a changed catalog or scope refuses output.

Schema limits impose two concurrent requests per proxy, a shared 256 MiB budget for owned byte buffers and reserved upstream chunks, a 30-second deadline across scope reads, transport, verification and response emission, and 64 KiB output chunks. Per-object existing bounds are 4 MiB index, 64 KiB manifest and 64 MiB file. Scope revision and membership are reread before each upstream and outgoing chunk. Cancellation/error/timeout releases reservations and concurrency slots. An already-delivered chunk cannot be recalled if revocation occurs later; revocation terminates subsequent output. Existing BLAKE3 verification is synchronous, so an abort can be observed before or after that computation but cannot interrupt it mid-call.

Native fixture + real loopback Hub run 20261227T062552924Z-12108-rejm5a passed filtered index, canonical manifest, verified exact file, path/origin/method denial, redirects, file tampering, provenance mismatch, revision and same-revision membership changes, cancellation of stalled scope read, midstream revocation, oversized input and concurrency recovery. Node crypto independently verified the fixture SHA-256. The repo test-file request timed out after 300 seconds; the focused repo typecheck also timed out after 300 seconds. These results do not prove full WGPU authority: the browser-native commit fence remains separately unresolved by the browser owner, and an end-to-end live issued-scope/Hub/browser replay is still required. They also do not constitute a full Rewriting release result.

Final native rerun additionally checks bare query and fragment delimiters; those are rejected even though URL.search/hash report empty strings.

Native run also exercised scope membership revocation while an upstream index stream was in progress.

The final native run also tested aborting an unconsumed response and a stalled transport, followed by successful slot reuse.

## Exact local source receipt

SHA-256 of live files read for this receipt; this is not a sealed repository generation.

- `0a1343ca3d5bd8b383ae6348b6c4b9ff38beacbedaad25c371bd280bfba58317` — `🧰️framework/🔨️modules/🔌️plugin-module/🌎️hub-source/🧬️schema/🛰️scoped-proxy/🔣️.json`
- `2e56ea1b595cede3836a6cca7a1b6a769842721e8c7977f3c2a71dface1aeb3f` — `🧰️framework/🔨️modules/🔌️plugin-module/🌎️hub-source/🧬️schema/🛰️scoped-proxy/🟦️.ts`
- `cc70ad9c9fb69e59b1f019e0930097ce5db042e5c70bc8959e8a2cb73386fdf9` — `🧰️framework/📦️packages/🟦️typescript/🔌️plugin-module/🌎️hub-source/🧬️schema/🟦️.ts`
- `daaca5031ffafcbba5ebad6dec50082cda5b6fcebf6f450ed8c465081d7037ad` — `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🌎️hub-source/🟦️.ts`
- `caa3c36a1a579a6c33243509f8dff06d169be6f574b920124e541144e189bef7` — `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🌎️hub-source/🛰️scoped-proxy/🟦️.ts`
- `d142c550894bd82fe9b9ed7583a099bcaf9cc43505c5c456c69280d4fee56aa0` — `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🌎️hub-source/🛰️scoped-proxy/🧪️tests/🔣️.json`
- `e9131a6b8bb303c8b62680f8901f38cddc6180f0003f4d3f77ad4f801cff6704` — `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🌎️hub-source/🛰️scoped-proxy/🧪️tests/🟦️.test.ts`
