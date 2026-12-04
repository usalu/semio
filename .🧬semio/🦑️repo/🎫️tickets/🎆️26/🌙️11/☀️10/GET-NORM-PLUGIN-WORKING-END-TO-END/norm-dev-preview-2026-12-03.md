# Norm development preview — December 3, 2026

The Standards preview listened at [http://127.0.0.1:6033/](http://127.0.0.1:6033/). The home page returned HTTP 200. All five retained prototype component receipts and bridge modules returned HTTP 200 and matched the staged files byte-for-byte.

The normal `@semio-tech/semio-tech-play:serve-standards` target with prebuilt dependencies waited for the previous Repo graph service generation. I stopped that dev-only attempt and started the existing host-only preview on the same port with a 1,024 MiB retained capacity grant. It reuses the already staged prototype bundles. The host logged an Original parent invocation error during lazy activation for each of the five components. I deferred the single-route DIN V 18599 browser smoke before admission to keep memory available for the Structural release link. Complete interactive readiness remains unverified. The preview was stopped after the Structural build lost its scheduler runner. The preview capacity process was the last recorded scheduler writer during the stall. That timing is evidence of contention, and does not by itself establish the cause.

## Restored preview

I restarted the preview on port 6033 after confirming that the host could grant a smaller 768 MiB reservation. Both `http://localhost:6033/` and `http://127.0.0.1:6033/` returned HTTP 200 after the restart. The preview is serving the existing prototype bundles. Lazy activation still logs the missing parent invocation, and a complete browser route remains unverified.

Both home-page endpoints subsequently returned HTTP 200 again. The activation audit found that Norm and Norm Energy prototype source lists are stale against the live tree. Each of the five retained prototype bundles also disagrees with all three retained source snapshots on the shared check-results module, so none of those snapshots can authenticate the old preview cohort. The supported Standards serve Script supplies the Original invocation for lazy materialization. An interactive preview still needs a current browser cohort. [Activation audit](play-preview-invocation-audit.md)

## Loopback reachability recheck

One GET to localhost timed out after four seconds while the IPv4 request returned HTTP 200. A parallel retest returned the same 3,905-byte HTML with HTTP 200 on localhost and IPv4. Localhost resolved promptly to 127.0.0.1 first and ::1 second. Direct IPv6 refused the connection because the preview listens on IPv4 loopback. The intermittent timeout did not recur in the parallel retest, and its cause is unconfirmed. The [direct IPv4 URL](http://127.0.0.1:6033/) remains available as a second way to reach the shell.

## December 4 release-backed preview

The preview is back on port 6033 and now serves the authenticated Structural release from the same checkout. Both the localhost document and the Structural JavaScript component’s core Wasm returned HTTP 200 on port 6033. EN 1992 and EN 1994 are the only staged release routes in this preview. Their full route passes were on the isolated replay port. The other standards await full-cohort activation.

## December 4 corrected Structural promotion

The development host on port 6033 now serves the corrected Structural release. Both routes were verified on the isolated replay host before promotion. Localhost returned HTTP 200, and the served core Wasm matched SHA-256 `1835fc5efd567b0c63eb257d460c85e92aef9af66378ebf9072948665ee943c7`. The user preview stages EN 1992 and EN 1994. The full 15-route activation awaits the complete cohort.

## Supported development entry point

The standard development command is `repo run @semio-tech/semio-tech-play:serve-standards`. It selects the Standards scope, prototype profile, and port 6033 with five prototype activation dependencies. The general Play `dev` and `serve` targets also select port 6033 and use the prototype workspace activation.

The live preview for this ticket stages the verified release receipts from the managed checkout before starting Vite. Its ticket launcher accepts a managed source and selected cohort. The standard development target does not read that selector. A general verified-cohort preview would belong in the supported entry point with source and receipt validation, capacity accounting, and cleanup ownership. The current scoped live preview continues to use the verified ticket launcher.

[Play target](/Users/ueli/Documents/semio/🏢️semio-tech/🎡️play/📋️project.json:236) · [Invocation audit](play-preview-invocation-audit.md)

## Full-cohort preview handoff

The full-profile handoff is gated on separate coordinator, delivery, route, pane, joint and server evidence from the managed checkout. Before changing port 6033, it checks that the current live delivery still matches the previous recorded browser artifact hashes and can be restaged from publication. It verifies the new preview’s actual HTTP delivery against the full acceptance hashes and restores the verified previous cohort if activation or HTTP verification fails.

The current Structural release on port 6033 matched all nine served artifacts byte-for-byte against the successful scoped Play replay. Three mocked handoff controls passed for successful promotion, restoration after activation failure, and refusal to stop the live server when publication had changed. The actual full handoff awaits a same-source browser verdict.

## December 4 pressure interruption

During the prototype Wasm build, the preview stopped responding to HTTP while Repo’s host warden showed the owned preview process suspended under a guard decision. Repo resumed the original process automatically once the host settled. The warden then reported no stopped processes. Localhost returned HTTP 200 again and the served Structural browser core matched SHA-256 `1835fc5efd567b0c63eb257d460c85e92aef9af66378ebf9072948665ee943c7`. The process and capacity grant were preserved throughout.

## Full prototype live on port 6033

The full prototype run published and passed from managed source `7474e93ae456af679b6c5602d1c0d50ce22808b3c2e2d1ecc5133840b46da215`. All 15 routes drew geometry, completed fixture-picker round trips, and loaded 45 archive receipts in total. The browser recorded zero runtime faults and failed requests. All 15 pane tests passed. The EN 1992 remedy reduced utilization from 1,468% to 97%, and Undo returned it to 1,468%. Geometry revisions 2, 3 and 4 reached the canvas. The 97% result displayed **Unverified basis** for the pending parameter in the fixture.

The preview handoff passed its live check. The new port 6033 process serves five prototype components. Each serves nine artifacts whose hashes match the browser replay, for 45 verified served artifacts. An independent request to localhost returned HTTP 200 after the switch. [Norms preview](http://localhost:6033/)

## Later Warden availability check

During the native follow-up, direct HTTP timed out on the running preview. The Warden recorded a guard suspension and automatic resume 78.3 seconds later for the same PID. At 379 MiB observed tree memory, the process had an original 768 MiB reservation. The IPv4 loopback returned HTTP 200 after resume. This is a recurring host contention issue. The preview owner and its verified artifact cohort stayed the same.

## Interactive service handoff

The prototype handoff pre-admitted the replacement before stopping the previous listener. The new process holds a genuine 768 MiB retained interactive-service grant and is recorded as a service by the scheduler. It serves the same verified source checkout. The post-handoff probe checked all 45 served hashes across five components against the authenticated replay receipts. Both localhost and the IPv4 loopback returned HTTP 200. At that check the Warden was holding the host in danger and had paused two other process trees. The preview process was unsuspended. Danger and ceiling handling remain part of the service's resource policy. [Interactive-service implementation and tests](INTERACTIVE-SERVICE-GUARD.md)

## Loopback address check

After the interactive handoff, direct HTTP requests to `localhost:6033` and `127.0.0.1:6033` each returned HTTP 200 and the same 3,905-byte Play HTML document. This service listens on IPv4 loopback. An explicit `[::1]:6033` request was refused. The direct link is [127.0.0.1:6033](http://127.0.0.1:6033/).

The active Vite child (PID 93458) owns the checkout snapshot hold for `7474e93ae456`. Repo’s snapshot pruner skips snapshots with a live holder. The preview stages its browser artifacts in a claimed serve instance for the lifetime of the listener.
