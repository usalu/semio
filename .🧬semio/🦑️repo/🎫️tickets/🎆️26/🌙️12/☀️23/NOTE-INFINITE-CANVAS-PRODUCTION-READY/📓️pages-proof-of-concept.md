# Note Pages proof of concept

Staged and verified locally on 2026-12-27T04:22:07+01:00, ahead of the December 27 14:00 deadline. The Pages checkout is `/Users/ueli/Documents/note.semio-tech.com` on `⛳wip`, with the build at its root. The build remains uncommitted and unpushed.

- Artifact `ee1d483a4a379b860f6b849a501811100d6ed5a9b7582118af681a7fd0e3cd04`, profile `prototype`.
- 183 regular site files, 106.1 MiB. All bytes match the source inventory and the responses from the Pages checkout HTTP server at `http://127.0.0.1:6083/`.
- The same fingerprint opened the editor, saved to the device, restored the full document after reload, and reopened the same document in a second tab in Chromium, Firefox, and WebKit. All twelve persistence checks passed with zero page faults. A fresh rerun after staging repeated all twelve and measured editor startup at 1.46 s in Chromium, 2.88 s in Firefox, and 2.27 s in WebKit on this host. The browser matrix ran against the fingerprint-identical source directory.
- The Pages deploy transaction preserves existing files outside its inventory. The existing `CNAME` received a trailing newline while keeping the same domain.
- This build uses the earlier runnable prototype guest and browser bundles. It predates the latest source changes and the release offline-cache registration. Production still requires current Cargo capture provenance, descriptor, release journeys, and the remaining workflow work.

The tooling entry point `stage-proof-of-concept` requires the exact prototype footprint and passing browser matrix. Production `publish` keeps its full evidence gate and can replace the managed prototype inventory. The prototype installer refuses to replace a qualified release.

A second staging pass preserved the same audited fingerprint. The deployment and cancellation-gate tooling passed all 19 Node tests. The longest absolute path in the deployed inventory is 150 characters.

At 06:35 CET the same installed Pages fingerprint passed three additional Chromium journeys in 20261227T053417992Z-17316-cv8b5g. Mobile touch passed 13 checks, keyboard-only editing passed 11, and switching between system dark and light appearance passed three. All three reported zero browser faults. The catalog run 20261227T052555442Z-91366-fu3o8x also passed 36 checks with zero faults, including preview content for each of the 17 insertable kinds.

At 06:47 CET, 20261227T054734063Z-11896-poco1a confirmed that none of the 183 sealed files is ignored by Git. The longest absolute path remained 150 characters. The served identity, page, and CNAME bytes still matched the local checkout. The installed prototype predates static offline-worker assembly; separate controlled three-engine tests cover the current offline worker source.

At 06:46 CET the same installed artifact passed 17 Chromium checks for audio playback, video playback, file preview, and unchanged media and file payloads after reload in `20261227T054629846Z-1131-yf1je9`. This run predates the new attachment download control and its required candidate check. At 07:17 CET a read-only Git status still showed the staged inventory available for the user to commit on `⛳wip`, and the local HTTP endpoint continued returning the sealed prototype identity.

At 07:54 UTC an independent Python inventory check rehashed all 182 managed contents in the actual Pages checkout and matched the live manifest on port 6083 in `20261227T075440997Z-60714-ourzos`. The inventory and manifest together are 183 files. The proof fingerprint remains `ee1d483a4a379b860f6b849a501811100d6ed5a9b7582118af681a7fd0e3cd04`.

Before the 14:00 CET proof deadline, I independently rehashed the installed Pages checkout again at 13:56 CET (`20261227T125636996Z-66251-ja4ihr`). All 183 managed files, including the manifest, still represented artifact `ee1d483a4a379b860f6b849a501811100d6ed5a9b7582118af681a7fd0e3cd04`; total size was 111,293,947 bytes and the longest managed absolute path was 150 characters. The live localhost responses for the manifest, entry HTML and CNAME matched the staged bytes. This is the proof installed and browser-verified at 04:22 CET. The production watcher continues independently.

At 08:48 CET on December 28, the independent checkout check again verified all 183 files and the localhost responses against the same artifact (20261228T074813756Z-95993-huh47z). The refresh of the release descriptor succeeded with 604 units. Its capture, executable and source inputs were verified and the exact capture was promoted at 08:36 CET (20261228T073610451Z-33512-eiq082); the WASI capture was still pending. The prototype was left available throughout.
