# glTF component route audit

The variant schema declares the global production packages `semio-hub-stdio-component` and `semio-hub-stdio-mesh-component` alongside narrower `semio-hub-stdio-gltf-owner-component` and `semio-hub-stdio-mesh-gltf-prototype-component`, with manifests and outputs (`✏️s/🧑‍💻dev/🎭️variants/🧊️stdio-gltf/🧬️schema/🔣️.json`). The component-stage test describes alternates as development declarations and requires explicit variant declaration to admit their otherwise undiscovered manifests (`🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🧩️component-stage/🧪️tests/prototype-target.test.ts:14-33`). Fresh component and merge paths resolve production manifests without supplying that declaration (`🏭️fresh-component/🟦️.ts:369`, `🧩️merge/🟦️.ts:30,45`). This is evidence against assuming the native release uses alternates; the exact top-level selection still needs a complete call-chain trace before asserting that categorically.

The native site path requires issued generation custody, and the explicit `--component-source` route requires its exact selected native carrier (`🧑‍💻dev/🚚️distribution/🧪️tests/local-site.test.ts:31-50`). Neither proves an alternate package is eligible for production. No sanctioned release alternative or reliable held-size comparison was established in this bounded audit; no build was run.


## Fleet and held release recheck

At 02:09 UTC the read-only fleet hosts report classified `g1-m12` as free (7,750 MB available, 13.3 GB disk free), but also flagged it `receive-only`, `unsealed`, and awake status unreported. The dedicated `fleet why-not-ready` query returned exit 2, “The fleet store could not be read.” A free host therefore does not establish an eligible remote component compiler or artifact publication route. No work was launched.

The held-release site path verifies a pinned frozen lane, release model intents, exact source closure and JSON/Pack descriptor equality before and after the body (`🔌️plugin/📦️model/📸️local-site-proof/🧊️held.ts:50-70`). The explicit component-source test rejects a missing carrier (`🧑‍💻dev/🚚️distribution/🧪️tests/local-site.test.ts:44-49`). The published-emitter option is explicitly prototype-only (`🔌️plugin/🖨️describe/🧪️tests/🧩️component-stage/🟦️.ts:127-139`). These routes do not establish a lighter ready release build with fresh custody and the exact candidate smoke gate. No executable alternative was verified in this bounded review.


## Later release-path observation

At 03:10 UTC the read-only fleet readiness query for `g1-m21` reported ready but degraded because its native stage keeps failing and is retrying. The only host marked free was `g1-m12`, still receive-only/unsealed with awake state unreported. Local capacity reported danger and swap pressure and still listed the browser-describe process. None of these observations establishes a fresh, custody-preserving alternative. Await the existing descriptor result or verified worker/storage recovery before retrying the official release route; no duplicate work or collection was launched.


## Native runner recheck

At 03:48 UTC the only host marked free was `g1-m12`, still reported receive-only/unsealed and awake unreported; `fleet why-not-ready` could not read the store. A bounded authenticated read of the changed selector, package preflight and collection from that host did not return within approximately 90 seconds and was stopped. No peer source match or eligible native execution was established. `repo fleet run test-file` and `repo fleet run cargo check` are official admission-bound operations, but require a verified eligible worker and a full matching source closure; three matching files alone would not prove the closure. No new native job was launched.


## Descriptor stage offload boundary

The normal descriptor stage has a transparent fleet offload (`🔌️plugin/🖨️describe/🧩️component-stage/🟦️.ts:102-135`). It ships an existing component and digest-pinned emitter, keys the stage by both digests, verifies the returned JSON/Pack pair and verifies component identity before landing. This can save local descriptor emission when a qualified fleet accepts it, but it does not produce the fresh component or replace its source receipt. It cannot establish that the currently queued process has reached this stage. At 03:58 UTC browser-describe PID 84790 remained in a 768 MiB swap admission wait, and g1-m21 reported native degraded. No observed task-owned exited scratch was proven safe to reclaim.
