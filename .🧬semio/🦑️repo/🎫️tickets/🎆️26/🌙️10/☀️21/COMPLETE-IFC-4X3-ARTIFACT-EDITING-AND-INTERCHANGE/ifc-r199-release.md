# Standalone IFC Pages R199

Staged and independently byte-verified on December 29 at 15:28 UTC. The checkout contains 8 static files and 6,485,607 bytes, inventory `dcab79d23e1f7d8a50cd7d2e046edda2e69bf205f3539c576d156d4b217d443f`. The user retains commit and push.

Certified scalar export proves the original owner and argument shape against the retained STEP record, and binds its value to the active history. Plain scalar edits avoid a whole-model snapshot copy. Exports that append new entities continue to obtain the authoritative snapshot suffix. The source verifier still refuses an incorrect record type, argument count, value preimage or scalar domain.

- Median export planning on a 901,033-byte fixture with 20,000 additional records went from 102.22 ms to 0.040 ms over five observations per build. UTF-8 certification, splicing and download still process the source bytes. Baseline `20261229T152522451Z-88914-co7n40`, revised `20261229T152717208Z-3166-cbu6ga`.
- Chromium edited and downloaded the same file. All 901,033 bytes matched the original with the single logical-value substitution, SHA-256 `5c2e8acef41ed19609f34a2c84f4014a639729bdc1456499e2972dcb23674f6b`, receipt `20261229T152807367Z-9311-hzl2bn`.
- The ordinary source suite passed 11 checks and 81 assertions `20261229T152717205Z-3163-2d55ur`. Its new case forbids a whole-model read and verifies rejection of a retained property with the wrong argument count. This case failed on the previous planner `20261229T152515502Z-87920-8jzs2c`. Ordinary strict TypeScript `20261229T152717218Z-3164-iism9y`.
- Authenticated candidate `20261229T152704831Z-1654-4fkvpj`, guarded install `20261229T152709842Z-2158-kd9wu2`, ordinary build `20261229T152717211Z-3165-mnzyzt`, byte comparison `20261229T152733639Z-5047-dr7fjd`, stage `20261229T152814500Z-10113-nrpuv6` and installed verification `20261229T152823166Z-11202-d4f21p`.
- [R198](ifc-r198-release.md) verifies keyboard-only measurement. [R197](ifc-r197-release.md) covers byte-preserving IFC export and its expanded managed suite passed 93 checks and 867 assertions. The native component site and authoritative shared IFC editing remain open.

The exact R199 packaged Worker ran independently against IFC4 and IFC2X3, passing two checks and 56 assertions. The Worker SHA-256 is `3b81babdac561d35f06565343c70ad987ac601bd1d2093daeb2cf26673975d59`, receipt `20261229T153111452Z-34476-12ewxr`.
