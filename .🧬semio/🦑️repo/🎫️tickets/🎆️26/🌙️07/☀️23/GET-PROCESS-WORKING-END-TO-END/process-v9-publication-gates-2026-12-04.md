# Process V9 publication gates

Recorded 2026-12-04 08:06 CET. The current V9 source receipt names `sha256:d0bfa4313d4622d42e923e24167cdc79b2b633abcceb982faf16bed2ba31866f`. SHA-256 of the descriptor bytes in custody follows.

- 🧩️component under `🏭️process`: `fc5ed43ed129441379a411ce7ca334bbfb489fa0309310bec841549e2c25320e`. Live bytes match: true.
- 🧩️component under `🤖️robotic`: `5af38acb270f93421b804dd67a247f761a3cb5b93d57c5f809d3feba30404c24`. Live bytes match: true.

The active Cargo process reached the final Process component crate. The publication owner is running with the installed History capability scenario enabled. Both companion browsers and the cold verifier are attached to this candidate. The preview-release marker is present with the expected terminal value. The publication verdict is pending at this checkpoint.

Six asset tests passed with 23 assertions, including streamed Wasm probe compilation, held descriptor identity, and source-bound mismatch evidence. Seven Python custody tests passed and Ajv independently verified nine custody vectors. The grouped controller guard and serial batch checks passed. The composite oracle passed a complete simulated result and refused thirteen mutations of its evidence. These checks cover the admission and evidence machinery for the next gates. The actual component pair and mounted results remain pending.

## Actual grouped preflight · 08:31 CET

The repository-managed grouped Firefox preflight ran with both History reference and installed History capability enabled. It exited 0 with `preflight-complete status=0` and wrote the staged fixture receipt at `🗑️generated/process-v9-actual-browser-preflight-fixtures/receipt.json`. This was the normal preflight against the real current scenario and machine inputs, with its own tag. The mounted run remains gated on the pair publication.

## Independent fixture receipt check · 08:32 CET

Independent Python SHA-256 verified all 30 scenario hashes and all 50 staged files against the actual preflight receipt. Scenario hashes cover the bytes after the shell removes trailing line feeds. Fixture hashes cover the raw files. The staged directory contains exactly the listed fixture files and its receipt.

## Paired publication completed · 09:01 CET

The managed publisher wrote `published status=0` for `full-d1204-wasi-mesh-v9` after completing both 12-file browser bundles and activation. Both published binary descriptors match their held source copies byte for byte. The publisher’s same-source identity checks wrote the following pairs.

- process has published Wasm and provenance identity `fa61e33c8f6ebd88d09929170cd28b65dd11c94acc8c903f176ab8b64c98fb5b f8d5e091ab9d720a594503ad092810abc1cfc496bc834468a671864eeb42c219`.
- process-extension-robotic has published Wasm and provenance identity `f59e59064eb378def5098e99ad971c9535c85bd369e012d9eabfcf665cef5869 625172e96aae1f6b184f84ac93263f51a739fd502149a8f11a8789b371406ce0`.

The grouped Firefox owner has entered its browser gate. The companion Chromium, Viewer and cold owners remain live. The source-bound publication is complete. Native archive fixtures, mounted browser results and live collaborative verification remain open. The canonical dev launcher now reports generated-input preparation, with no listening port at the last process-tree check.

## Mounted preview refusal and recovery · 09:08 CET

The original grouped Firefox preview bound port 6022 and then returned HTTP 503 for the installed Robotic receipt. The controller ended `grouped-firefox status=1` before any browser scenario. The two published component receipts remain valid. Production guard verification reproduced the failure against the real installed bundle. The installed bytes matched the canonical transformation, but the activation row named the component receipt file hash instead of the digest of the complete module.

The activation helper now uses the production complete-module digest for both components. The focused regression passed with four assertions. Reactivation is queued in session 8663 under the existing host capacity policy. A retained-source Firefox rerun controller is being prepared to reuse the existing publication. Chromium now accepts a distinct grouped-run tag. Seven controller tests passed, including refusal to proceed on the old terminal when a new grouped run is selected. Its replacement owner 80424 waits for the recovered Firefox tag and the existing Viewer result.

## Corrected activation and retained Firefox rerun · 09:12 CET

Reactivation exited 0 on the already-published Wasm pair. Independent Python SHA-256 over 40 Process files and 39 Robotic files reproduced the complete-module activation digests. Both committed activation rows match those digests. The fresh Firefox controller in session 85206 reacquired the original source lane and launched the grouped child without compiling or publishing either component again. Its live owner is 90377. The original refused run remains a separate terminal result. HTTP receipt verification and mounted scenarios for the new run remain pending.

The managed reactivation wrapper had made no dispatch and was retired after checking that it had no children. The bounded streaming activation ran through the repository’s light tool path, leaving normal capacity admission in place for the browser preview and tests. The native Viewer continued compiling while the separate cold native gate waited for admission.

## Served receipts passed and Hub runner corrected · 09:16 CET

The recovered Firefox preview served both expected publication receipts, descriptors and JavaScript files. The actual probe reported `Process activation verified`; the earlier installed Robotic HTTP 503 did not recur. The next Hub subprocess then exited 127 for its three Bun calls because `acceptance.sh` used an unset `BUN_DIR` and invoked `/bun` instead of its already resolved executable. The helper now uses the same pinned `BUN_BINARY` throughout. The integration fixture supplies a pinned executable and confirms all three expected commands use it. It failed before the fix and passes now.

A fresh retained Firefox owner 12776 in session 56796 uses the existing V9 publication under tag `full-d1204-firefox-v9-hubfix`. The updated Chromium owner 13440 waits for that tag and the existing Viewer result. The failed prior Hub result remains intact. No component rebuild or republish was started.

## Recovered Hub gate passed · 09:18 CET

The `full-d1204-firefox-v9-hubfix-b` grouped run passed all four Hub checks. Both published component identities verified, the owned preview answered on loopback TCP 6022, and the activated receipt, descriptor and JavaScript files matched the served bytes. The controller then requested its 1,800 MB light Firefox scenario grant. No mounted scenario verdict has appeared yet. The canonical dev launcher independently refreshed the generated plugin registry (75 crate owners and 158 playgrounds). Its process tree had no listener at the same sample.
