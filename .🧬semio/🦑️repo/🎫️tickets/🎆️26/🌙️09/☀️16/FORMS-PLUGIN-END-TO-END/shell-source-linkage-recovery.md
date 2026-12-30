# Forms shell source linkage recovery

Real Forms React prelink 20261227T044056408Z-16910-guyxr4 traversed 2,219 modules and reported 75 missing export or file edges. This lane claimed ShellHost, Shell, ShellHelpers and DocumentLibrary; other owners handled store, UI, World3d, Canvas and Interpreter. Later prelink 20261227T044728546Z-33235-ct90ny reported six residual edges before the subsequent recoveries.

These missing files were restored create-only from signed g1-server responses after matching local importer hashes (for DocumentLibrary shell, eight importers matched and the ninth independently evolved but retained the same import and passed export analysis). Hashes:

- 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⏳️busy-sign/🟦️.ts — 524bfe4f979cfee74fde7fc24253d43e3f541fcdfcf533104bf486e67c5c7b3e
- 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧭️session/🟦️.ts — 267f97305cef966a0ba3a07ff8c2ccbe63d6f424f7a9b1f883b4ff01f99df617
- 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧱️storage-limit/🟦️.ts — 8d7c9941f83dd8993a5a1bf8fae132e6532453b7e9f6103a1749721b0075bf45
- 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔀️document-switch/🟦️.ts — 8773b254e36a9770f5d61a33e9d2505ff1f9f7e01fd28a89f3106a4118c31e5d
- 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🔤️notice-words/🟦️.ts — f1c1e0a8d2fb93585032bcc905a86d67c75f5df595de870de40ebe183fddd250
- 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧰️tool-choice/🟦️.ts — 0814f8cfc18edd42202b5a401c1ed0c523f8c6b281e07674541ff5696e9dd63b
- 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⏸️held-command/🟦️.ts — 5c502c8bfb93f08b2b169f888b5dd503e2b99ce355d5beb139b1e1e78799ed5c
- 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧩️contributions/notice.ts — 79642fac7d01d22c445c461fd8c1e04855d2560c86e829a6d280a9b8d4e063ff
- 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⏳️creation-progress/🟦️.ts — 99a33dff407eda6dc8d3e956984074d7d35ebe32dc44fc65923358987ce39d4e
- 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📐️layout-hotkeys/🔸️apply-named-layout/mode-tools.ts — 4480950ba6b896d730ca20657c3dbd03a44c6dd298ecc1f07862ddd566d5eea2
- 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🧯️blocked-storage/🟦️.ts — 165c88994169b9b2ba0fafb8ad4f938b9e6f30948a11bddc65a3257bcc79b1af
- 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🪝️shell/🟦️.tsx — be451d0d431b32511a8b7bca877be5ed2bc38067198d31c6312089d250059dde
- 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⏳️creation-progress/🟦️.tsx — a0d11d845cbb04d68588c7d00709b8211bbd2ee4f2f0ee72a6836029fb4cc938
- 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⏳️creation-progress/🔣️.json — 3405211dab7aa3a1ec08b4dc6ecc56af51b3636da71ab04a7bbafbfdfb62d7d6
- 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⏳️busy-sign/🟦️.tsx — 7356af68b33086289b0bf6e5cfb780983c300aee4d963571fd9c7fe5f1e08b68
- 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔀️document-switch/🟦️.tsx — aa072d3c6c30a96551e81c287cf67b8f08d720a672b4af029d6a1bca6c2a383a
- 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/💾️save-state/🟦️.tsx — a6925efa77b5b43907179066ed27a51d2f41efbb7ac31b3e8627c604c01460e3
- 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🚪️opening/🟦️.ts — 5368b01d4376fe2bb28189ff7895ab57348666f391028e80f18822c60c093704
- 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🚪️starting-cover/🟦️.ts — afd27ce7bbb302320676135815bf63ee79790845075fd967c75dfd0687bc874a
- 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🟦️.tsx — 5745b0154da0e5d5ccd2ecf92106132f02d5680418e5c6c8109bac222a630e04
- 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧱️storage-limit/🟦️.tsx — 8b54beece4c9b2ddd11df9400db072c37ea9a3c1febbdcc5698059ae4747e1c2
- 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧩️contributions/notice-vocabulary.json — 3dd7dd9e3192b731c3ab73f3a7cd3896e4ecf948a4b4ff1e189df6e811c8cb6e
- 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⏳️busy-sign/🔣️.json — d7ee4699495873e4da3fb0d9d7bba2c40e222726bfdb984cbdaa0cd6d0a4dd65
- 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔀️document-switch/🔣️.json — a3dabbbd71247ca16f4895bfac1bd947389ff99b8ee4a26a9c7dade67b5823ed
- 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧱️storage-limit/🔣️.json — ea4819c112e21a5b29c56752c3aa42ca3e949891fdc96f36c9e344d8a87e1b3a
- 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🔤️notice-words/🔣️.json — 81d2cb465e6b97a3185ff841a076abce2ee74721909918f5c0dd6560efe31f23
- 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧬️schema/🔣️.json — be1ce035665611d1429fd0531005b7d367da4f163e5086553337d54a9bba37f5
- 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🛬️file-drop-port/🧪️tests/🧫️fixtures/🔣️.json — c1bbd445b37e378223800fb05bcdca0ab8f4b1f9c1bd74765b2579002ad3e702

Signed g1-m17 supplied purely additive createToolRegistersV1 and passiveCameraLoadCancellationV1 definitions; their actual local importers matched the peer, and no existing source lines were removed (20261227T045009355Z-40644-u6gzzc). The complete newer file-drop port and direct callers/tests synced concurrently; its import funnel previously retained only the first file. The funnel now carries the full declared set and rejects mismatched or over-limit sets before dispatch. The authored neutral set fixture, independent mime-types mapping, per-app register behavior and SQLite camera predicate passed four focused tests / 34 assertions (20261227T045719128Z-60579-idao6z), after initial missing-export refusal 20261227T045337174Z-50445-ugksq5. The static funnel assertion is a source seam, not a browser run.

The full prelink is owned by the coordinator. No native compiler or browser job was launched on this lane.
