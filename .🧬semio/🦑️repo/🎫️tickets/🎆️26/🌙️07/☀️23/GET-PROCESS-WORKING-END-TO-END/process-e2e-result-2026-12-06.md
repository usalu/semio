# Process3D End-to-End Acceptance

The normal managed React prototype playground built and served Process3D on macOS. Installed Google Chrome 158.0.8127.37 passed 229 steps across all seven selected scenarios with zero browser errors. Vite hot reload was disabled to keep tests stable during concurrent edits. The served route returned HTTP 200 after the suite.

## Publication

The launcher was `SEMIO_VITE_HMR=0 S_OS_PORT=6022 repo capacity run --memory=2048 -- repo ./📜️script.ts dev playground process3d react prototype`. The current Process source digest was `68f44729656910531e79e8e358e8f1aae785880392b022aa3016fefcd66f8fb2`. The guest provenance SHA-256 was `a20632584d2300e79bbb809b834f3981373ab4306ac855296e792302e15fd503`. All five native runs staged one component with 11 stage runs and zero failures. Their durations were 4,330, 1,631, 966, 483 and 333 seconds. The final two runs compiled two units each, confirming reuse in those passes.

The private activation SHA-256 was `fda978f67747f6cdb028562aa84c0e5f8cec444ec169e1ec0e402cde9de08d21`. The shared activation SHA-256 was `7ebb2971ca5f560df9476217beae7c43fd2bc2e673b1837594b424b58a3fd402`. Process, Concrete, Metal, Robotic and Wood formed the exact boot closure. Production verifiers checked component, descriptor, transpile, activation and browser receipts and hashed the served module files before, during and after the suite. All three receipt checks agreed.

| Component | Served files | WASM SHA-256 | Browser receipt SHA-256 |
| --- | ---: | --- | --- |
| process | 41 | `5d40c30c9bb5a947b84eb5dcb6913b5606f57564033487a0fc869d3fd9d98c92` | `79a18abc5eb226d5d153c7f2e4c5da14a5b9fb724ce106ed445175525a0945a8` |
| process-extension-concrete | 40 | `57f4d2bfdaa9a6c32053bc0d23f5d395cf101193a82e75d3f98b01bc8b444f9f` | `753bbfdaed91b843a3dad860e72ee78c841fe80d211c299aeeab397c99f9e78f` |
| process-extension-metal | 40 | `13dd659ce03f38a2fa7266ba5fb4a0b292f48ffff273154675040a5f70e1cde9` | `a06961bce1b792f84c8ba0ced3142300bff7b12e7383908cc87c1eec5714f4f7` |
| process-extension-robotic | 40 | `3079e819c87819aa6a8bbfa237772e5bd11ab9d06b0dee9373ce2ebaf33ef4d3` | `87c649e34ca9b02a32704eea90f1f280262d51e05c2c1489941c3f31809e7732` |
| process-extension-wood | 40 | `80c616a38737c838f7abd9ead1a6f0988a3af03f6b068062fc586b5fc3480f85` | `fe5b4682ac61243be7a42cb6808fb6bfc6a5b0bbf63402ae8c752c5a994c8b54` |

## Browser Evidence

| Scenario | Passed steps | Final differing canvas pixels | Report SHA-256 |
| --- | ---: | ---: | --- |
| boot | 1 | 80,717 | `939b86a77f9dd8c6e6189688247babad9111cb042a4a4069c8b5494567d20d4f` |
| role-commit | 7 | 79,395 | `0f3ed631a08d4567542a61b09865439982ab19c6300ff76008cb4f64f376e45f` |
| role-cancel | 8 | 80,717 | `86c88bf4a37018c23b6b99fe29693c4b73c04830f73007bd06c2357643152562` |
| viewer | 30 | 80,717 | `d2328c857268bcaddfb648705567bf73cb4a11bb9a965f9f33e2980ba47d4bc4` |
| historyedit | 32 | 80,711 | `32d805771e3d1ca004ad94cf29ab4de448e7fcdc9d185cc9c098c33c201f6c4e` |
| machines-robotic | 65 | 46,208 | `30f1db6059031599eaf6e6916f1a3820754cb3b46ba4e32166115c693a924707` |
| world | 86 | 45,705 | `dcc8483db1708afa8627ae18df4b602acd881354269f3fed8d2f18d13fc4460f` |

The role-commit route settled Concrete Forest at seven steps and 14.0896 m³ through the role handoff. Cancelling during a queued role switch kept the four-step Demo. Viewer exported and restored the exact Demo after an intervening document mutation. History Edit exercised editing, replay and archive handling. Robotic exercised seven machine operations. World tested rendered geometry, face editing, camera and timeline behavior. Its final reorder used trusted dragstart, dragover, drop and dragend and produced the exact expected row order.

- viewer @run/viewer.semio-archive 9,784 bytes and SHA-256 `1dcf80444fac8f08b60070cd27c21dc07a71885436110580c62b1566f00fce8b`
- historyedit @run/he-document.semio-archive 16,352 bytes and SHA-256 `b620e5235e5fad1e33a24e38683e19a53b2a8a2175251949ee081fbae4b28f76`

Each report was independently checked against the current scenario SHA-256 and ordered step names, Chrome version, production guest identity and its runner's logged verdict. Playwright drove installed Chrome directly. The complete native acceptance record is the December 5 suite with 525 successful tests. The December 6 focused native cancellation run, schema laws, JavaScript and scoped type checks provided regression coverage. Native Linux and Windows execution remained unverified because fleet had no endpoints. The production prototype profile was kept for this build. [Checks and repairs](process-e2e-coordination-2026-12-06.md) [Development speed](process-development-speed-2026-12-06.md)
