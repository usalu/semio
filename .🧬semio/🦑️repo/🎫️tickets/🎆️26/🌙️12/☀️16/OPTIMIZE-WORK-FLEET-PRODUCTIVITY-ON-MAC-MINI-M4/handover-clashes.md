# Handover clashes

**Correction 21:40:** 31 rows earlier listed as fleet deletions were new files that the worker created after its first save; the loader had defaulted them to "changed". They are not deletions and are no longer here. Only 9 real deletions remain (all m03, all removed by the landing run of this ticket, none by anyone else, none by m04 or m01).

**Rule used (corrected 20:25):** the author base is the last version the worker had applied. The workers stopped following the fleet at their last journal put: g1-m03 17:25:04, g1-m21 17:29:07, g1-m10 17:27:39, g1-m17 17:28:39 (Dec 20, local). A file is a clash if, after that point, any other origin wrote a version that is neither the version in the fleet at that point nor the worker bytes (also if it was written and later reverted, marked transient), if the live file differs from the version the fleet had when the worker saved it, or if the fleet deleted a file the worker kept editing. Clashes inside the install are listed too. No per-path cursor of the workers was available (`heads.json` holds only bucket hashes, `converge.json` only a status), so a worker that lagged before its last put may have more clashes than listed.

Saved copy = the worker bytes under `/Users/ueli/.local/share/semio/unpublished-edits-2026-12-20/`. Times are local (Dec 20). Scope: `install` = inside the install set of the plan.

## g1-m03

### source: 

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `Cargo.toml` | install | 289e15e1 / 12-20 15:49:39 | d5f1dece / - / unpublished-on-fleet-disk | `tree/g1-m03/289e15e18fd019ca42ec1462ab973927415b258c26278f372f859d1bf827714a` | worker changed 3+/9- lines around data rows; fleet (unpublished-on-fleet-disk) changed 2+/0- lines around data rows |  |

### source: rk/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🧗️ladder/🧪️tests

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🧗️ladder/🧪️tests/🔣️.json` | install | f5aa7a56 / 12-20 06:58:21 | 340c52c0 / 12-20 11:11:40 / g1-m12 | `tree/g1-m03/f5aa7a56b28d896d7097f1742af6dc57058e3ff4c0a0879a9a5c46fe8647abb4` | worker changed 23+/171- lines around base, now, modified, cases; fleet (g1-m12) changed 0+/0- lines around data rows |  |
| `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🧗️ladder/🧪️tests/🦀️.rs` | install | 7f282a95 / 12-20 06:58:21 | 7ee2a1f9 / 12-20 11:11:41 / g1-m12 | `tree/g1-m03/7f282a9551f157a695c040a64b490b794bbe9f3015be6fa8285221a3da01144e` | worker changed 21+/33- lines around closed_ladder_rows_match_the_neutral_cases, only_a_bounded_scalar_record_is_decoded, projection_matches_neutral_vectors, reader_projects_only_completed_valid_uncancelled_sidecars; fleet (g1-m12) changed 0+/0- lines around data rows |  |

### source: amework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🎫️queue

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🎫️queue/🦀️.rs` | install | 1cb75401 / 12-20 07:03:14 | 3f7615ef / 12-20 12:03:33 / g1-m12 | `tree/g1-m03/1cb75401f88f93ffd85c62eddd6606915599a586d970969d149e92862b7655b6` | worker changed 1+/0- lines around data rows; fleet (g1-m12) changed 19+/26- lines around physical_charges, let, committedMegabytes, Some |  |

### source: dules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/📸️pressure-checkpoint

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/📸️pressure-checkpoint/🟦️.ts` | install | f2ff2135 / 12-20 12:23:26 | 5ffbcef4 / 12-20 14:45:23 / g1-m04 | `tree/g1-m03/f2ff2135d8f2bbca106ea86f02e70da16234c14c62f34bd9a0ac37aac63eb982` | worker changed 171+/11- lines around Row, Input, CensusRow, GrantLink; fleet (g1-m04) changed 12+/1- lines around PressureCheckpointInputV2, createPressureCheckpointsV2, createPressureCheckpointsV1With |  |

### source: ️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts` | install | 9343e921 / 12-20 18:23:37 | f2b0446b (transient, reverted) / 12-20 20:21:49 / g1-server | `tree/g1-m03/9343e921fc01dace679c892d9d7d92f59dc21e12dbeae83242ae31fb3c149553` | worker changed 2+/10- lines around readHostWardenStateV1, value, if, state; fleet (g1-server) changed 0+/0- lines around data rows |  |

### source: 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🟦️.ts` | install | 6352866e / 12-20 18:23:37 | 5c24c018 (transient, reverted) / 12-20 20:21:49 / g1-server | `tree/g1-m03/6352866ec08db019a23cc616faf448b0f36715b14dff87ae397e380245c609d9` | worker changed 25+/4- lines around HostWardenRowV1, hostWardenStateFreshV1, wardenMonitors, uncoveredPressure; fleet (g1-server) changed 0+/0- lines around data rows |  |

### source: ️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🤝️handover/🧪️tests

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🤝️handover/🧪️tests/child.ts` | install | faae159d / 12-20 14:30:33 | aa354ba4 / 12-20 14:46:56 / g1-m04 | `tree/g1-m03/faae159dc37749d1d34d98cdb8a257e49d88bbac2097178adca5b7e07ae4b038` | worker changed 8+/6- lines around source, pid, lock, sleep; fleet (g1-m04) changed 9+/2- lines around evidence, arm, if |  |
| `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🤝️handover/🧪️tests/🟦️.test.ts` | install | bf86a482 / 12-20 14:30:33 | 1d2ba52e / 12-20 14:46:56 / g1-m04 | `tree/g1-m03/bf86a482daf30be1419d0729d74b7c538a5d75c0e76aa6d5116eb6786f8dda70` | worker changed 2+/2- lines around data rows; fleet (g1-m04) changed 5+/2- lines around evidence, expect |  |

### source: modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🤝️handover/🧬️schema

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🤝️handover/🧬️schema/🔣️.json` | install | 73274b08 / 12-20 14:28:48 | 441f0298 / 12-20 14:46:36 / g1-m04 | `tree/g1-m03/73274b089ffc5c03795f0cf7f33b38dba777dd3dc9bd1d237e43b1587ee84ba2` | worker changed 133+/1- lines around Ready, type, additionalProperties, required; fleet (g1-m04) changed 141+/1- lines around Ready, type, additionalProperties, required |  |

### source: ramework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧬️schema

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧬️schema/🔣️.json` | install | c4deb385 / 12-20 18:25:47 | e56dcec9 (transient, reverted) / 12-20 20:21:49 / g1-server | `tree/g1-m03/c4deb385fa134f35b769d71ea71e6ef03a9627751226dc97b6e1e8d76cb40c2c` | worker changed 3+/0- lines around StatePublicationPolicy, uncovered; fleet (g1-server) changed 0+/0- lines around data rows |  |

### source: 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧺️unmanaged

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧺️unmanaged/🟦️.ts` | install | 05eb3667 / 12-20 12:20:51 | 7d29d687 / 12-20 14:49:38 / g1-m04 | `tree/g1-m03/05eb3667cb1b3d179ddc0f4368711ee4dc5b92d4b872284b53f3cd56aae38e65` | worker changed 2+/2- lines around HostProcessRowV1, table; fleet (g1-m04) changed 2+/2- lines around HostProcessRowV1, table |  |

### source: /🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🏗️artifact

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🏗️artifact/🟦️.ts` | install | dc6b0792 / 12-20 08:33:03 | a88811e9 / 12-20 15:39:58 / g1-m13 | `tree/g1-m03/dc6b07926c722fc1f570d7986f99310664956836a7dc00753e355187c656f675` | worker changed 2+/2- lines around withArtifactCompilerAdmissionV1, overhead; fleet (g1-m13) changed 4+/3- lines around withArtifactCompilerAdmissionV1, completed, onCompleted, overhead |  |

### source: artifacts/🏗️native-build/🎟️admission/🔖️owned-growth/🔌️delivery/🧪️tests

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔖️owned-growth/🔌️delivery/🧪️tests/🦀️.rs` | install | fbc34f61 / 12-20 06:59:07 | f46408df / 12-20 15:20:22 / g1-m21 | `tree/g1-m03/fbc34f61bedf7581c6b06bd1a077c589e228b65cfd15fb0763ceafdcca9f81de` | worker changed 21+/18- lines around the_private_delivery_matches_the_shared_corpus, _, the_bootstrap_spelling_and_limit_match_the_authored_schema, child_selection_requires_exact_frame_and_process; fleet (g1-m21) changed 0+/0- lines around data rows |  |

### source: 🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔖️scheduler/📥️capture

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔖️scheduler/📥️capture/🟦️.ts` | install | e06fb16a / 12-20 08:22:41 | a93c2405 / 12-20 17:42:16 / g1-m16 | `tree/g1-m03/e06fb16a462af22d74d2dd54fb9278f563a78325bc52dd667734b39da31cc509` | worker changed 42+/51- lines around limits, receipt, diagnosticsTail, rows; fleet (g1-m16) changed 18+/54- lines around policy, executables, diagnostic, lines |  |

### source: s/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔖️scheduler/🧪️tests

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔖️scheduler/🧪️tests/capture.test.ts` | install | d575f2b8 / 12-20 08:23:24 | DELETED / 12-20 17:48:29 / g1-server | `g1-m03/d575f2b898f90b3079aa02e73eea1696642586ce3fa54be1ebe8f51ab5e1e191` | the fleet deleted this file after the worker saved it | DELETE NEWER, DELIBERATE. The landing run of this ticket wrote these exact bytes at 17:46 and removed them again at 17:48:29 because the test failed against the live design that replaced it (capture, receipt-miss, authored plan, release progress or source-admission clock); the bytes stay in the saved copy. BREAKS BUILD (test): the returning test fails against the live code. |
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔖️scheduler/🧪️tests/miss.json` | install | af92c076 / 12-20 08:23:58 | DELETED / 12-20 17:48:29 / g1-server | `g1-m03/af92c076393195ce125143130b40e54dcfe1420344aecb675fa857d4bd42dbc3` | the fleet deleted this file after the worker saved it | DELETE NEWER, DELIBERATE. The landing run of this ticket wrote these exact bytes at 17:46 and removed them again at 17:48:29 because the test failed against the live design that replaced it (capture, receipt-miss, authored plan, release progress or source-admission clock); the bytes stay in the saved copy. BREAKS BUILD (test): the returning test fails against the live code. |
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔖️scheduler/🧪️tests/miss.test.ts` | install | cb7b0c1a / 12-20 08:25:10 | DELETED / 12-20 17:48:29 / g1-server | `g1-m03/cb7b0c1a76f7d37eb00d27235ae011a3d3969ded006b756213395c2795e6d2c4` | the fleet deleted this file after the worker saved it | DELETE NEWER, DELIBERATE. The landing run of this ticket wrote these exact bytes at 17:46 and removed them again at 17:48:29 because the test failed against the live design that replaced it (capture, receipt-miss, authored plan, release progress or source-admission clock); the bytes stay in the saved copy. BREAKS BUILD (test): the returning test fails against the live code. |
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔖️scheduler/🧪️tests/🔣️capture.json` | install | 186ef7b1 / 12-20 08:23:24 | DELETED / 12-20 17:48:29 / g1-server | `g1-m03/186ef7b1ccefaaf1b7d1c006674163188ed1d324dcb87956c04681409e8a5a2a` | the fleet deleted this file after the worker saved it | DELETE NEWER, DELIBERATE. The landing run of this ticket wrote these exact bytes at 17:46 and removed them again at 17:48:29 because the test failed against the live design that replaced it (capture, receipt-miss, authored plan, release progress or source-admission clock); the bytes stay in the saved copy. BREAKS BUILD (test): the returning test fails against the live code. |
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔖️scheduler/🧪️tests/🟦️.ts` | install | f247566c / 12-20 07:04:34 | d0ae3ae1 / 12-20 17:46:47 / g1-server | `tree/g1-m03/f247566c4276d8ff4e8c94f9b4f9fc018b781bc956c86ebded78fe30b2ffaea7` | worker changed 6+/3- lines around the standalone compiler wrapper receipt covers physical proc, root, expect, path; fleet (g1-server) changed 23+/4- lines around SchedulerReceiptV1, the standalone compiler wrapper receipt covers physical proc, root, expect |  |

### source: /🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔖️scheduler/🧬️schema

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔖️scheduler/🧬️schema/🔣️.json` | install | 0a2c136e / 12-20 08:23:58 | f4903714 / 12-20 15:40:02 / g1-m18 | `tree/g1-m03/0a2c136e9fdc1481383759d42879ece727426fe3ae1d22736da204a145be2b69` | worker changed 4+/4- lines around Capture, const, ReceiptMissReason; fleet (g1-m18) changed 0+/0- lines around data rows |  |

### source: 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🦀️.rs` | install | 46714dca / 12-20 07:03:18 | 444a5ce4 / 12-20 17:22:39 / g1-m21 | `tree/g1-m03/46714dca662cb6971ea7452611b30a66ae4dea24e037c1304161985e40f9c52c` | worker changed 11+/11- lines around OwnedCompilerAdmission, wrapper_pid, local_input_key, frame; fleet (g1-m21) changed 33+/8- lines around is_owned_compiler_selector, owned_growth, dispatch_cli, run |  |

### source: odules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🪶️sparse

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🪶️sparse/🟦️.ts` | install | ec789b43 / 12-20 12:06:28 | ceb0cc2d / 12-20 15:33:35 / g1-m13 | `tree/g1-m03/ec789b43db98ed1edaf54bab892a76d0cc5b6f22b2c535c6bcaefccadf1c3f0b` | worker changed 5+/4- lines around nativeImageSparseGrowHostShortV1; fleet (g1-m13) changed 0+/2- lines around nativeImageSparseGrowHostShortV1 |  |

### source: 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🟦️.ts` | install | b264ff9d / 12-20 15:15:47 | 766ebd5a / 12-20 17:14:22 / g1-m02 | `tree/g1-m03/b264ff9d27842f7eb5b7e7693d2688c0a58934dd96ca7e299765dbcee4ea4862` | worker changed 13+/31- lines around FundedChildScope, withNativeStorageFundedChildReservationV1, settledNativeNoAppendFundingRefusalV1, scope; fleet (g1-m02) changed 33+/5- lines around JournalGrantRefusal, storageCustodyV1, resource, lease |  |

### source: 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📋️plan

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📋️plan/🟦️.ts` | install | 0c59f574 / 12-20 07:51:00 | d09b368a / 12-20 15:38:02 / g1-m18 | `tree/g1-m03/0c59f574b154920d3507097dfa4534d70f1b32a591bb163f6d17bde555af600b` | worker changed 17+/0- lines around CargoArtifactAuthoredPlanV1, cargoArtifactAuthoredPlanV1, check, for; fleet (g1-m18) changed 20+/0- lines around CargoArtifactAuthoredPlanV1, planIdentity, selectedUnits, generated |  |

### source: modules/🏃️process/📦️artifacts/🏗️native-build/📋️plan/🧪️tests/🔎️authored

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📋️plan/🧪️tests/🔎️authored/🔣️.json` | install | aee7e81f / 12-20 07:56:25 | DELETED / 12-20 17:48:46 / g1-server | `g1-m03/aee7e81f9e56b7b337412d65eb6f95ffededb31725e4b7ffb6bae1f1882077ec` | the fleet deleted this file after the worker saved it | DELETE NEWER, DELIBERATE. The landing run of this ticket wrote these exact bytes at 17:46 and removed them again at 17:48:46 because the test failed against the live design that replaced it (capture, receipt-miss, authored plan, release progress or source-admission clock); the bytes stay in the saved copy. BREAKS BUILD (test): the returning test fails against the live code. |
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📋️plan/🧪️tests/🔎️authored/🟦️.test.ts` | install | dad3fcae / 12-20 07:56:25 | DELETED / 12-20 17:48:46 / g1-server | `g1-m03/dad3fcae16cc0bfc866dfdaf7fa39faf6c4ad8f9fd35421ac587514e226af44f` | the fleet deleted this file after the worker saved it | DELETE NEWER, DELIBERATE. The landing run of this ticket wrote these exact bytes at 17:46 and removed them again at 17:48:46 because the test failed against the live design that replaced it (capture, receipt-miss, authored plan, release progress or source-admission clock); the bytes stay in the saved copy. BREAKS BUILD (test): the returning test fails against the live code. |

### source: amework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📋️plan/🧬️schema

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📋️plan/🧬️schema/🔣️.json` | install | 5b54ed21 / 12-20 07:51:00 | 4131a55e (transient, reverted) / 12-20 17:46:47 / g1-server | `tree/g1-m03/5b54ed2189b7bec08850835075d86242638b4a864c5bfedd2b619046401d661a` | worker changed 1+/0- lines around AuthoredPreflight; fleet (g1-server) changed 4+/1- lines around const, maximumComparisons, maximumLabelUnits |  |

### source: framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📣️diagnostics

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📣️diagnostics/🟦️.ts` | install | 2299cd17 / 12-20 08:33:03 | 42c38186 / 12-20 16:54:10 / g1-server | `tree/g1-m03/2299cd177b08df1f91ef5a63977b6cf5af142636e532257b396e181f085227e5` | worker changed 25+/0- lines around ReleaseCompilerUnitOutcomeV1, createReleaseCompilerUnitProgressV1, if, policy; fleet (g1-server) changed 44+/23- lines around ReleaseCompilerUnitOutcomeV1, createReleaseCompilerUnitProgressV1, if, policy |  |

### source: ss/📦️artifacts/🏗️native-build/📣️diagnostics/🧪️tests/📈️release-progress

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📣️diagnostics/🧪️tests/📈️release-progress/units.json` | install | c721e8a8 / 12-20 08:32:26 | DELETED / 12-20 17:48:29 / g1-server | `g1-m03/c721e8a847472a915971561e232b95ae140a00c4ffa23a46d5fec8a5c6b35d25` | the fleet deleted this file after the worker saved it | DELETE NEWER, DELIBERATE. The landing run of this ticket wrote these exact bytes at 17:46 and removed them again at 17:48:29 because the test failed against the live design that replaced it (capture, receipt-miss, authored plan, release progress or source-admission clock); the bytes stay in the saved copy. BREAKS BUILD (test): the returning test fails against the live code. |
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📣️diagnostics/🧪️tests/📈️release-progress/units.test.ts` | install | b2e8491f / 12-20 08:32:26 | 0a6affe2 / 12-20 18:06:13 / g1-m02 | `g1-m03/b2e8491f9d022d550ffdabe6455aa4762eb216323bf83b87156154b84cf38bb2` | no common base: worker version created it (around release progress presents bounded broker outcomes in observe, oracle, sum, expected), fleet already has a different version; they differ by 32+/23- lines |  |

### source: ework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🕸️units/📥️capture

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🕸️units/📥️capture/🟦️.ts` | install | 8c40515a / 12-20 07:56:25 | 4d6dd952 / 12-20 15:29:11 / g1-m21 | `tree/g1-m03/8c40515a64a7b5bbca3d5edcc92ad6c880adb9264d62473f67fdb56d36fcb160` | worker changed 5+/3- lines around CargoCompilerPlanningRequestV1, ownedLock, if, effectiveLock; fleet (g1-m21) changed 5+/5- lines around CargoCompilerPlanningRequestV1, ownedLock, lock, startedMs |  |

### source: 🧰️framework/🔨️modules/🏃️process/🔒️leases

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🔨️modules/🏃️process/🔒️leases/🟦️.ts` | install | d966e68e / 12-20 16:59:13 | 8ce6f5cf / 12-20 17:03:35 / g1-server | `tree/g1-m03/d966e68e97ad9025553f12f29b11c4648cbf82c8551f5beee04a2810790cd04a` | worker changed 6+/5- lines around constructor, if, row, LeaseTimeoutHolderV1; fleet (g1-server) changed 32+/17- lines around leaseTimeoutHolderOfV1, constructor, if, row |  |

### source: ing/📥️invocation/🏃️process/🧪️tests/📈️progress/⏱️source-admission-clock

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🧪️tests/📈️progress/⏱️source-admission-clock/🔣️.json` | install | 6bc49e45 / 12-20 07:44:31 | DELETED / 12-20 17:49:48 / g1-server | `g1-m03/6bc49e451216f87353dd3494452dd966ac12216c7cab8906a4bc53ce0628638a` | the fleet deleted this file after the worker saved it | DELETE NEWER, DELIBERATE. The landing run of this ticket wrote these exact bytes at 17:46 and removed them again at 17:49:48 because the test failed against the live design that replaced it (capture, receipt-miss, authored plan, release progress or source-admission clock); the bytes stay in the saved copy. BREAKS BUILD (test): the returning test fails against the live code. |
| `🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🧪️tests/📈️progress/⏱️source-admission-clock/🟦️.test.ts` | install | 4dee7673 / 12-20 07:44:31 | DELETED / 12-20 17:49:48 / g1-server | `g1-m03/4dee7673cc0cc64202f07d44e87f04b63adeeff9dae5dcd5fe77c1b6d8f234b4` | the fleet deleted this file after the worker saved it | DELETE NEWER, DELIBERATE. The landing run of this ticket wrote these exact bytes at 17:46 and removed them again at 17:49:48 because the test failed against the live design that replaced it (capture, receipt-miss, authored plan, release progress or source-admission clock); the bytes stay in the saved copy. BREAKS BUILD (test): the returning test fails against the live code. |

### source: 🧰️framework/🔨️modules/🏃️process/🪪️agent-sessions/🧭️ancestry/🪟️native

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🔨️modules/🏃️process/🪪️agent-sessions/🧭️ancestry/🪟️native/🟦️.ts` | install | 59aec60c / 12-20 08:40:03 | 1fca271b / - / unpublished-on-fleet-disk | `g1-m03/59aec60ccc7dbe6676d4203a643eb34960ed470d0c10c28a9c753eec3ae1d106` | worker changed 10+/3- lines around ticks, windowsFileTimeUnixMillisecondsV1, second, if; fleet (unpublished-on-fleet-disk) changed 10+/3- lines around windowsFileTimeUnixMillisecondsV1, second, if, ticks |  |

### source: 🧰️framework/🔨️modules/🧵️job/⏱️context/🛬️observed

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🔨️modules/🧵️job/⏱️context/🛬️observed/🦀️.rs` | install | e6174aa1 / 12-20 08:25:03 | 7407273e / 12-20 13:34:31 / g1-m04 | `tree/g1-m03/e6174aa1144454076ea5e846acbc7aeacc9a79adf05b33fa2b349ec9b1a11717` | worker changed 19+/4- lines around with_native_receiving_exact_scoped, with_native_receiving_scoped_test; fleet (g1-m04) changed 4+/2- lines around data rows |  |

### source: 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📡️stdio/🎟️capacity

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📡️stdio/🎟️capacity/flight.ts` | install | af4a4419 / 12-20 07:14:19 | 722667f6 / 12-20 13:22:01 / g1-m04 | `tree/g1-m03/af4a4419d6b19e24a5dc17317fd8c8362f6f198aa080e3f8266070211d0dccf9` | worker changed 4+/5- lines around if; fleet (g1-m04) changed 0+/0- lines around data rows |  |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📡️stdio/🎟️capacity/🟦️.ts` | install | f261a73f / 12-20 07:08:34 | 0871f384 / 12-20 13:04:24 / g1-m14 | `tree/g1-m03/f261a73f4f4f0e185dd85f83f5a47a1a8df177d2900d50df4098cf59b3e73882` | worker changed 27+/4- lines around pendingBuilds, startNextBuild, if, start; fleet (g1-m14) changed 6+/6- lines around ScriptInvocation, withMcpBuildCapacityV1, if, run |  |

### source: 🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/📦️packages/🦀️rust

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/📦️packages/🦀️rust/Cargo.toml` | install | ac34f6ae / 12-20 16:07:57 | 8c31662c / 12-20 17:38:21 / g1-m16 | `tree/g1-m03/ac34f6ae55c7aeee712d72de761e780057cf02c5b94de32461aaf09de4abe5df` | worker changed 5+/10- lines around data rows; fleet (g1-m16) changed 4+/4- lines around data rows |  |

### source: 🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🟦️.ts` | install | 3762fa2b / 12-20 14:20:05 | 7bb91338 / - / unpublished-on-fleet-disk | `tree/g1-m03/3762fa2b9b5d39d3bea095c5a6c6f73c76ecbf9035fa9d140212e5c3739ee7c3` | worker changed 22+/4- lines around leaseDirectory, plan, publishedReceipt, receiptDigest; fleet (unpublished-on-fleet-disk) changed 10+/1- lines around if, nativeReleaseOriginV1 |  |

### source: 🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🧬️generation/🚪️dispatch

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🧬️generation/🚪️dispatch/identity.rs` | install | d4acedf0 / 12-20 09:29:07 | 8789fba9 / 12-20 11:53:36 / g1-server | `tree/g1-m03/d4acedf0a135f8ddbb8b2df3834b23722f7381de7417d523231f1317be59280b` | worker changed 87+/24- lines around SCHEMA, pub, LazyLock, policy; fleet (g1-server) changed 0+/0- lines around data rows |  |

### source: cts/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/🔏️signed/🧪️tests

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/🔏️signed/🧪️tests/cache.json` | install | 7cf8d433 / 12-20 09:39:34 | b8474727 / 12-20 14:17:56 / g1-m04 | `tree/g1-m03/7cf8d4338cfe2cab2f1602a8cda8761a0fcde9f4491f0ea9989fb55550172291` | worker changed 8+/33- lines around toolchain, machineA, machineB, platform; fleet (g1-m04) changed 0+/0- lines around data rows |  |

### source: framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/🔣️.json` | install | 515ef037 / 12-20 10:17:31 | c1ae9660 / 12-20 14:08:06 / g1-m04 | `tree/g1-m03/515ef0371d30ab05aa67225a9bfe6d009e2072f8b2f33e83e11a461e21a11779` | worker changed 31+/0- lines around cataloguePreflight, const, directory, source; fleet (g1-m04) changed 31+/1- lines around cataloguePreflight, const, directory, source |  |

### source: 🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/🟢️green

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/🟢️green/🟦️.ts` | install | d208ec7a / 12-20 14:15:50 | ae4f05c2 / 12-20 17:57:00 / g1-server | `tree/g1-m03/d208ec7a1af7a1966a2f90343a5c6d14679f094e9e1c8d703c8a53b8cfcf119e` | worker changed 14+/6- lines around recordGreenContractsV1, if, recordRetainedGreenContractsV1, GreenPublicationResultV1; fleet (g1-server) changed 11+/4- lines around GreenReceiptV1, adoptGreenRepoReleaseV1, receipts, select |  |

### source: modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🧪️tests

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🧪️tests/retained-reader.json` | install | 0141c3ff / 12-20 08:11:25 | 7763b491 / 12-20 15:32:32 / g1-m21 | `tree/g1-m03/0141c3fffd82f1efd2d08999eab34ae0b02fcc441a00879b34d84d7a8f929330` | worker changed 85+/65- lines around mode, cases, entry, relation; fleet (g1-m21) changed 0+/0- lines around data rows |  |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🧪️tests/retained-reader.test.ts` | install | 9cf38fe3 / 12-20 08:11:25 | 7cc713be / 12-20 15:32:33 / g1-m21 | `tree/g1-m03/9cf38fe304c8ae4d081f2c2d6cbfaf23938c4a43c5357b90217cc09844333d7e` | worker changed 48+/10- lines around compiler store borrow requires a live in-process owner and r, select, world, invocation; fleet (g1-m21) changed 0+/0- lines around data rows |  |

### source: oducts/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🏗️native-build

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🏗️native-build/🟦️.ts` | install | c6775d12 / 12-20 08:33:57 | 4ceee8c3 / 12-20 17:21:36 / g1-m21 | `tree/g1-m03/c6775d12b33383c2ebc36af17ec04e86ab2722df4c839ed33dd942f96bb01205` | worker changed 43+/11- lines around CargoArtifactPlanV1, RepositoryCompilerStoreV1, RepositoryCargoArtifactOptionsV1, inspectHeldRepositoryCargoReleaseV1; fleet (g1-m21) changed 36+/3- lines around RepositoryCompilerStoreV1, result, if, receiptPath |  |

### source: ️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/🟦️.ts` | install | e867b334 / 12-20 10:00:52 | 850ee539 / 12-20 15:39:57 / g1-m21 | `tree/g1-m03/e867b33409f987d18c96072748490988594552485f86ec2cc4f68ae8a5f578ac` | worker changed 11+/6- lines around runRepositoryRetainedCargoCheckV1, authority, if, projected; fleet (g1-m21) changed 1+/1- lines around data rows |  |

### source: odules/📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🏗️built-artifacts

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🏗️built-artifacts/🟦️.ts` | install | e5878659 / 12-20 09:46:40 | 14e2e694 / 12-20 14:19:36 / g1-m04 | `tree/g1-m03/e587865939606fecd704a3783f7fcdb2af4ff3528f0293050c5f7b36a2dc7915` | worker changed 9+/6- lines around ResourceLeaseControl, BuiltArtifactsRequestV1, environment, outcome; fleet (g1-m04) changed 11+/4- lines around BuiltArtifactsRequestV1, allowed, outcome, if |  |

### source: 🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🧰️setup

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🧰️setup/🟦️.ts` | install | d93e8239 / 12-20 09:46:40 | ce204beb / 12-20 14:20:11 / g1-m04 | `tree/g1-m03/d93e82395b8ac199d587ceb5c442dab7c151a128c07b9f72b69149ebbb88a108` | worker changed 9+/6- lines around SetupOptionsV1, if, shape, placementStarted; fleet (g1-m04) changed 5+/4- lines around SetupOptionsV1, if, published |  |

### source: 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/mcp-identity-timeout.ts` | install | 1efc991c / 12-20 07:07:32 | 95a59ead / 12-20 16:56:16 / g1-m14 | `tree/g1-m03/1efc991c8e49a6623f05521d6b82e8253f7b8b79527849aaebb89c6b64075d23` | worker changed 25+/5- lines around IdentityBudgetV1, mcpIdentityBudgetV1, admissionMilliseconds, computeMilliseconds; fleet (g1-m14) changed 7+/5- lines around mcpIdentityBudgetV1, admittedMcpIdentityV1, timeout, value |  |

### source: amework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🧪️tests

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🧪️tests/mcp-identity-admission.json` | install | 75664af5 / 12-20 07:07:00 | 026c1ed6 / 12-20 14:07:09 / g1-m14 | `tree/g1-m03/75664af5295d12a9492723861b656911dbd195f5e89f922ddf7a39c9c8301abc` | worker changed 5+/3- lines around data rows; fleet (g1-m14) changed 4+/3- lines around data rows |  |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🧪️tests/mcp-identity-admission.test.ts` | install | d98904ff / 12-20 07:11:57 | b4aa872b / 12-20 16:55:49 / g1-m14 | `tree/g1-m03/d98904ff43321a1facbaa92fa321e4168bdc7da554e3085f9a2657cb9b12167b` | worker changed 54+/5- lines around identity admission and computation have separate budgets, reference, work, expect; fleet (g1-m14) changed 6+/5- lines around identity admission and computation have separate finite budg, expect, reference, work |  |

### source: 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🟦️.ts` | install | 3415a042 / 12-20 10:40:29 | 9ee359ec / 12-20 15:59:48 / g1-m21 | `tree/g1-m03/3415a042a8e09fe3c26bc5ad5c6842efeb5bb81467db7ed10d876f17f2f81819` | worker changed 49+/18- lines around CargoSourceBoundaryPolicyV1, FrozenReleaseSourceLaneV1, CargoArtifactBuildPolicyV1, selectsCargoJsonV1; fleet (g1-m21) changed 8+/9- lines around CargoSourceBoundaryPolicyV1, requireRetainedCargoCheckInvocationV1, buildDirectory, boundary |  |

### source: products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/📸️retained-check

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/📸️retained-check/🟦️.ts` | install | db09ea00 / 12-20 09:53:00 | 4528d303 / 12-20 15:59:49 / g1-m21 | `tree/g1-m03/db09ea00188ee55c7d6be7962c2dd4f7571dfc6bd5cb6cd2dd4b8c1767263e9c` | worker changed 2+/2- lines around RetainedCargoCheckRequestV1; fleet (g1-m21) changed 9+/2- lines around RetainedCargoCheckRequestV1, requireRetainedCargoCheckInvocationV1, boundary, arg |  |

### source: /🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/📸️retained-check/🧪️tests

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/📸️retained-check/🧪️tests/🔣️.json` | install | 25f2c183 / 12-20 09:52:21 | 8777a157 / 12-20 15:40:43 / g1-m21 | `tree/g1-m03/25f2c1832457260519c8fcb3329800c702db4f6d5fa44c21ff27cc9cffc7b010` | worker changed 3+/1- lines around data rows; fleet (g1-m21) changed 1+/0- lines around data rows |  |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/📸️retained-check/🧪️tests/🟦️.test.ts` | install | 1c0b344d / 12-20 09:53:00 | c41dd14b / 12-20 16:00:29 / g1-m21 | `tree/g1-m03/1c0b344d17d6c1e19ff5799d2f54b14b17519f050dc944aa12b7b66541c96cab` | worker changed 3+/3- lines around the held cut selects one immutable Cargo library and binary , claim, if; fleet (g1-m21) changed 18+/3- lines around CargoProfileRenderedConfigurationV1, claim, expect, if |  |

### source: 🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/📸️retained-check/🧬️schema

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/📸️retained-check/🧬️schema/🔣️.json` | install | c5680ceb / 12-20 09:53:00 | 195b38df / 12-20 15:39:58 / g1-m21 | `tree/g1-m03/c5680ceba8eec71b984c5f491b0069aeaedf892041680ce1e82d53e6bbfdd760` | worker changed 3+/2- lines around title, required, profile; fleet (g1-m21) changed 2+/1- lines around required, profile |  |

### source: repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛰️broker/🔖️attempt

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛰️broker/🔖️attempt/🦀️.rs` | install | c3051bd3 / 12-20 09:22:59 | cb4f4991 / 12-20 18:06:58 / g1-server | `tree/g1-m03/c3051bd37a43675b4052d14a4aea5a13fba2a9533a387c2001048cb55e4788c7` | worker changed 8+/6- lines around issue_unit, issue_unit_with; fleet (g1-server) changed 88+/117- lines around IssuedUnit, units, funded, owns |  |

### source: roducts/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🦀️cargo/📥️request

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🦀️cargo/📥️request/retained_test.rs` | install | e502d0be / 12-20 15:26:46 | 88b27d80 / 12-20 17:25:44 / g1-m21 | `tree/g1-m03/e502d0bec04025d0be09cdc8a006b841348bc56af27f60914904e30b9a6ca25f` | worker changed 11+/3- lines around POLICY, supports, PATH, std; fleet (g1-m21) changed 9+/1- lines around POLICY, supports, PATH, std |  |

### source: ducts/🦑️repo/🔨️modules/📚️library/🏗️build/⚙️operations/📖️help/🗜️runtime

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⚙️operations/📖️help/🗜️runtime/🔣️.json` | install | ae9c8cb6 / 12-20 07:02:12 | 2293f20f / 12-20 19:15:52 / g1-server | `tree/g1-m03/ae9c8cb6837bd517079f3b1c908336c1af3285a3fe372d7824be642bfb2b9b60` | worker changed 1+/1- lines around when; fleet (g1-server) changed 1+/1- lines around when |  |

### source: ️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/⌨️command

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/⌨️command/🦀️.rs` | install | 5eae53c5 / 12-20 20:06:38 | d3e91820 / 12-20 17:41:40 / g1-server | `tree/g1-m03/5eae53c58fb5f3b2ebb4cb57574f6fb750f516ab612d45a87c02374e8ac240c0` | worker changed 4+/0- lines around Diagnostic, diagnostic; fleet (g1-server) changed 0+/0- lines around data rows |  |

### source: mework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🧬️schema

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🧬️schema/🔣️.json` | install | a873cbc8 / 12-20 15:22:18 | 030fd026 / 12-20 16:16:24 / g1-m21 | `tree/g1-m03/a873cbc831989f475ab7dddbddef0eed90ca1a13613d9bea2e1ac5d32984b184` | worker changed 12+/0- lines around currentExactSource, allOf, then, exactSource; fleet (g1-m21) changed 3+/0- lines around then, exactSource |  |

### source: /🔨️modules/📚️library/🏗️build/🏡️resident/🔐️consent/🔏️identity/🗝️machine

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🔐️consent/🔏️identity/🗝️machine/🟨️.mjs` | install | e45edf7f / 12-20 09:39:58 | 6b9b4b69 / 12-20 14:16:41 / g1-m04 | `tree/g1-m03/e45edf7f096a520caad4e1aff7bf0a556286ff7909abc00e38277833b7ba3edb` | worker changed 27+/1- lines around readMachineSigningFingerprintV1, if, owned, same; fleet (g1-m04) changed 21+/4- lines around stateOf, value, readMachineSigningFingerprintV1, if |  |

### source: ucts/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/🩺️why-not-ready

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/🩺️why-not-ready/🔣️.json` | install | 56dd67ff / 12-20 09:36:10 | a3097108 / 12-20 16:37:52 / g1-server | `tree/g1-m03/56dd67ffc909de321e1792b0ffb2de19389ae97c0767edd98f543a3f52c05c76` | worker changed 2+/0- lines around store-timeout; fleet (g1-server) changed 2+/0- lines around detail-record-sync-held |  |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/🩺️why-not-ready/🟦️.ts` | install | 132b209e / 12-20 09:32:36 | 82b56f63 / 12-20 16:37:52 / g1-server | `tree/g1-m03/132b209e7ba431210369d175ffd95ae90e3b5bdb95c30f4d40a2bff212bc38c3` | worker changed 25+/32- lines around originRoster, workers, if, serverGeneration; fleet (g1-server) changed 5+/4- lines around FleetBlockerEvidenceV1, staleCause, if, held |  |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/🩺️why-not-ready/🦀️.rs` | install | c3f46c0d / 12-20 12:43:34 | b5c90bdb / 12-20 16:37:52 / g1-server | `tree/g1-m03/c3f46c0d44271dd7e29f70769647feea3735cd22004403bd85ee26e0733ce425` | worker changed 59+/47- lines around pub, bounded_record, evidence, credential; fleet (g1-server) changed 1+/1- lines around data rows |  |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/🩺️why-not-ready/🧪️cases.json` | install | 54789fc0 / 12-20 09:36:27 | 32fcdfd4 / 12-20 16:39:47 / g1-server | `tree/g1-m03/54789fc0626ca5a773bac312412d00d3f0b1b685603e67ddd2214ddfe9c8df5e` | worker changed 36+/1- lines around storeTimeout, rosterLimits, directoriesAboveOriginLimit, filesAboveEntryLimit; fleet (g1-server) changed 31+/0- lines around name, evidence, origin, nowMs |  |

### source: mework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🛰️serve/⌨️command

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🛰️serve/⌨️command/🦀️.rs` | install | 0805af69 / 12-20 07:24:53 | 81efa899 / 12-20 15:02:03 / g1-m04 | `g1-m03/0805af69b060383e4fb63b9cadbfaee7e7c3519c2d8d47d96f743e7b348a529a` | worker changed 4+/4- lines around data rows; fleet (g1-m04) changed 4+/4- lines around data rows |  |

### source: 🧰️framework/🛍️products/🦑️repo/🔨️modules/🔌️mcp/🏗️build-surface

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🔌️mcp/🏗️build-surface/🦀️.rs` | install | 4526f060 / 12-20 07:17:39 | 6386fad9 / 12-20 17:44:22 / g1-server | `tree/g1-m03/4526f06088d345d5e3852f55a8677f8199f97d06cef7fd214e682203d31438ff` | worker changed 14+/7- lines around reference; fleet (g1-server) changed 15+/9- lines around reference |  |

### source: 🧰️framework/🛍️products/🦑️repo/🔨️modules/🔌️mcp/🖼️assets

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🔌️mcp/🖼️assets/🏗️build-surface.json` | install | 1bb189ad / 12-20 07:00:33 | 1b2b039f / 12-20 19:15:52 / g1-server | `tree/g1-m03/1bb189adcfa9e8a6412a6546192e5728c844d4f3e9596afa14d5ac7c090c29ce` | worker changed 1+/1- lines around data rows; fleet (g1-server) changed 3+/3- lines around data rows |  |

### source: 🧰️framework/🛍️products/🦑️repo/🔨️modules/🔌️mcp/🧪️tests/🧫️fixtures

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🔌️mcp/🧪️tests/🧫️fixtures/🏗️build-surface.json` | install | 33731c44 / 12-20 07:16:58 | 74307211 / 12-20 18:17:32 / g1-server | `tree/g1-m03/33731c447b9c91efbc0a4b42927042c138530ff72098da0acb8a2cd6364755bb` | worker changed 5+/0- lines around data rows; fleet (g1-server) changed 10+/4- lines around argv |  |

### source: oducts/🦑️repo/🔨️modules/🤝️shared-worktree/👷️worker-status/🚦️activation

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/👷️worker-status/🚦️activation/🟦️.ts` | install | e365ecaf / 12-20 15:28:13 | 12468352 / 12-20 17:07:38 / g1-server | `tree/g1-m03/e365ecafbdbb8c1ec8bcf441a0acebd92a650834992bcb0beae6c3045116ca0c` | worker changed 3+/0- lines around workerStatusProvisioningPhaseV1; fleet (g1-server) changed 4+/2- lines around workerStatusProvisioningPhaseV1, if |  |

## g1-m21

### source: les/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/📦️packages/🦀️rust

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/📦️packages/🦀️rust/Cargo.lock` | install | 5b4ba918 / 12-20 10:55:34 | ae2152cb / - / unpublished-on-fleet-disk | `g1-m21/5b4ba918cab14d99af2c8a6be74b9055b2b88f640927f2cd27547ef0434125cc` | no common base: worker version created it (around version, checksum), fleet already has a different version; they differ by 6+/6- lines |  |

### source: 🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔖️scheduler/📥️capture

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔖️scheduler/📥️capture/🟦️.ts` | install | f6d5d75d / 12-20 10:51:20 | a93c2405 / 12-20 17:42:16 / g1-m16 | `tree/g1-m21/f6d5d75da07ab8a46b45f31ff76071b1444658235b240c2bd2dd2c0a44524119` | worker changed 22+/11- lines around captureSchedulerOutputV1, limits, diagnostic, append; fleet (g1-m16) changed 18+/9- lines around policy, captureSchedulerOutputV1, executables, diagnostic |  |

### source: s/📦️artifacts/🏗️native-build/🎟️admission/🔖️scheduler/📥️capture/🧪️tests

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔖️scheduler/📥️capture/🧪️tests/🔣️.json` | install | 949f75c9 / 12-20 10:49:45 | 0e79ad7e / 12-20 17:42:17 / g1-m16 | `tree/g1-m21/949f75c9ab848aeda62110c7f24330dab0730186af52f69b32b2ed31f4114812` | worker changed 26+/1- lines around name, count, duplicate, overflow; fleet (g1-m16) changed 1+/1- lines around data rows |  |
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔖️scheduler/📥️capture/🧪️tests/🟦️.test.ts` | install | a7232738 / 12-20 10:51:00 | caeb0a9c / 12-20 17:42:17 / g1-m16 | `tree/g1-m21/a72327382ec16f55f1f2a9f3dda587535338fc6b514d529828cc6c08b9362145` | worker changed 27+/8- lines around scheduler artifacts obey the receipt limit independently of , db, row, lines; fleet (g1-m16) changed 23+/6- lines around stream, scheduler capture drains bounded Cargo records and rejects a, db, row |  |

### source: 🧰️framework/🔨️modules/📡️replication/🎮️mutation/🔺️diff

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🔨️modules/📡️replication/🎮️mutation/🔺️diff/🦀️.rs` | install | 95d12fc1 / 12-20 14:17:02 | 3bbba088 / 12-20 17:13:00 / g1-m14 | `tree/g1-m21/95d12fc1d517bd6c8162ce3962156cf21ae60605200e22292edd2fb0730c7d82` | worker changed 20+/20- lines around Row, Key, Patch, removed_len; fleet (g1-m14) changed 7+/6- lines around removed_index, moved_key, MutationApplyResult |  |

### source: ork/🔨️modules/📡️replication/🎮️mutation/🧳️retained/⚠️diagnostic/🧪️tests

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/⚠️diagnostic/🧪️tests/owning.rs` | install | d40e6147 / 12-20 12:26:03 | 1426d78d / 12-20 17:42:39 / g1-m16 | `tree/g1-m21/d40e61477c1680aeee051785f67e3a79afc74de711232f015386ff1d3f5aa60a` | worker changed 12+/1- lines around data rows; fleet (g1-m16) changed 2+/3- lines around data rows |  |

### source: les/📡️replication/🎮️mutation/🧳️retained/⚠️diagnostic/🧪️tests/📋️targets

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/⚠️diagnostic/🧪️tests/📋️targets/🦀️.rs` | install | 00f4ecd4 / 12-20 12:25:06 | 65976279 / 12-20 17:03:06 / g1-m14 | `tree/g1-m21/00f4ecd46b7e00029a2d27e2525db030afcd42e247e79fa59b6a6e58a1b197f3` | worker changed 61+/0- lines around diagnostic_owned_text_matches_fixture_and_closes, retire_lists, diagnostic_owned_text_refuses_truncated_utf8_and_zero_work_windows, diagnostic_list_refuses_truncated_utf8; fleet (g1-m14) changed 13+/0- lines around diagnostic_single_target_keeps_its_source_and_quotes_the_released_spine, let |  |

### source: dules/📡️replication/🎮️mutation/🧳️retained/⚠️diagnostic/🧪️tests/🧩️parts

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/⚠️diagnostic/🧪️tests/🧩️parts/🦀️.rs` | install | 148dff2d / 12-20 12:16:38 | 7632df54 / 12-20 17:42:46 / g1-m16 | `tree/g1-m21/148dff2db567538872512296abaee2c547a15350fa5b92bf03af4301a485504c` | worker changed 12+/0- lines around diagnostic_message_owner_copies_neutral_parts, for; fleet (g1-m16) changed 1+/1- lines around formatted |  |

### source: oducts/💻️os/🔨️modules/🌉️mcp/📡️stdio/📦️component-models/⏳️catalog-stage

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📡️stdio/📦️component-models/⏳️catalog-stage/🟦️.ts` | install | ee28b7fa / 12-20 06:49:41 | e9291186 / 12-20 13:09:57 / g1-m04 | `tree/g1-m21/ee28b7faaa64726513a9eae1fd4ea37a88a695cfd2ab1c6c99a54ec322b4fafe` | worker changed 18+/4- lines around createMcpCatalogStageGateV1, result, settle, wait; fleet (g1-m04) changed 19+/0- lines around McpCatalogStaleV1, createMcpCatalogRefreshV1, result, current |  |

### source: ️os/🔨️modules/🌉️mcp/📡️stdio/📦️component-models/⏳️catalog-stage/🧪️tests

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📡️stdio/📦️component-models/⏳️catalog-stage/🧪️tests/🟦️.test.ts` | install | 4ebb6997 / 12-20 06:49:24 | 453cc0c4 / 12-20 13:12:09 / g1-m04 | `tree/g1-m21/4ebb6997dfcf514fb8ed2ad71cc344ab090c72f1a70e643329c34e937aceeebe` | worker changed 23+/30- lines around first catalog stage result releases every waiter according t, db, row, gate; fleet (g1-m04) changed 0+/0- lines around data rows |  |

### source: 🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🦀️.rs` | install | 66d40ae3 / 12-20 18:18:10 | fcb50b3a / 12-20 18:06:58 / g1-server | `tree/g1-m21/66d40ae347f5a915b61f45a11eb167c5481e7aa0baca25a07f32726dbb855c01` | worker changed 1+/0- lines around data rows; fleet (g1-server) changed 0+/0- lines around data rows |  |

### source: s/📚️library/⚡️caching/📦️artifacts/🏗️native-build/📥️published/🔎️receipt

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🏗️native-build/📥️published/🔎️receipt/🟦️.ts` | install | 8c06a90d / 12-20 13:50:46 | c60a5667 / 12-20 15:12:48 / g1-m17 | `tree/g1-m21/8c06a90dedf80bde48314be14ccffca1e65c4f66a42f6815b241f2b599d97c57` | worker changed 20+/31- lines around ScriptInvocation, ResourceLeaseControl, NativeStorageReservationV1, match; fleet (g1-m17) changed 0+/0- lines around data rows |  |

### source: ary/⚡️caching/📦️artifacts/🏗️native-build/📥️published/🔎️receipt/🧪️tests

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🏗️native-build/📥️published/🔎️receipt/🧪️tests/🔣️.json` | install | 2dad7dcb / 12-20 13:50:04 | c7ba4deb / 12-20 15:11:13 / g1-m17 | `tree/g1-m21/2dad7dcb577e78ce95f7888e4217dd301e0fe3f2e7e1b15cc50dc951993e95a1` | worker changed 37+/1- lines around contract, cases, locator, valid; fleet (g1-m17) changed 0+/0- lines around data rows |  |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🏗️native-build/📥️published/🔎️receipt/🧪️tests/🟦️.test.ts` | install | 6d154b1e / 12-20 13:51:37 | 8f880db2 / 12-20 15:13:21 / g1-m17 | `tree/g1-m21/6d154b1e936af6a5d1c8bfe862a0d5177c5e21dd70356f2e8cb84df8aa7a6279` | worker changed 8+/20- lines around row, parent, published receipt locators agree with the independent schema, validate; fleet (g1-m17) changed 0+/0- lines around data rows |  |

### source: po/🔨️modules/📚️library/🏗️build/⌨️command/🛂️admission/📦️packages/🦀️rust

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🛂️admission/📦️packages/🦀️rust/Cargo.toml` | install | 0933806b / 12-20 17:43:15 | b261b640 / 12-20 20:14:49 / g1-server | `tree/g1-m21/0933806b2e979c4874959af3ef810b7f8b41981703eb060ae45ead66fe318ccb` | worker changed 2+/2- lines around data rows; fleet (g1-server) changed 0+/0- lines around data rows |  |

### source: s/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🛂️admission/🔁️reinstall

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🛂️admission/🔁️reinstall/🦀️.rs` | install | 06c7e3a4 / 12-20 19:30:22 | 4eddccc5 / 12-20 17:39:21 / g1-server | `tree/g1-m21/06c7e3a40905db67ab72e9b24e17a71e7406873cd67229fc9c4a0ebaf86136d3` | worker changed 38+/22- lines around SOURCE_FLUX_TEXT, serde_json, ANCESTOR, GONE; fleet (g1-server) changed 0+/0- lines around data rows |  |

### source: uild/🌐️remote-execution/🚀️offload/🛰️remote-operation/⌨️command/🧪️tests

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/⌨️command/🧪️tests/placement-budget.json` | install | 4b502cf9 / 12-20 07:04:28 | cfaf0526 / 12-20 19:40:26 / g1-server | `tree/g1-m21/4b502cf914c33a729771d87df02ba55d6475d37c11b541a1a43b9e03aa1d0df3` | worker changed 8+/8- lines around workerBudget, placement; fleet (g1-server) changed 99+/99- lines around name, requestedMemory, requestedHeadroom, learnedPeak |  |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/⌨️command/🧪️tests/placement-budget.test.ts` | install | a4dedf24 / 12-20 07:04:28 | ff6bc393 / 12-20 19:40:26 / g1-server | `tree/g1-m21/a4dedf2436965891011c1cae62d1a914d981c68b2b57d1d738027c95ec87b2a5` | worker changed 2+/1- lines around expected; fleet (g1-server) changed 3+/2- lines around expected, expect |  |

### source: ork/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/📤️promotion

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/📤️promotion/🟦️.ts` | install | 163da81e / 12-20 17:33:37 | 643559b0 / 12-20 18:21:33 / g1-m12 | `tree/g1-m21/163da81ebf0a78701addc13f3b4ddff08ddfd0bb20ad8265e7f1dacc416b8d9e` | worker changed 16+/6- lines around exact, if, adopts, paths; fleet (g1-m12) changed 10+/5- lines around SealedBlockedV1, if, adopts, transient |  |

### source: 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🟦️.ts` | install | ed42c67c / 12-20 17:34:59 | 3dfeb723 / 12-20 18:23:45 / g1-m12 | `tree/g1-m21/ed42c67ca2c44c225c0004145f0e2efbc9f283ae5aa90d42457e4b8384ccb814` | worker changed 3+/4- lines around sealedExactSourceV1; fleet (g1-m12) changed 2+/2- lines around sealedExactSourceV1 |  |

### source: framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/📖️texts

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/📖️texts/🔣️.json` | install | f5097023 / 12-20 09:55:45 | 6158b74f / 12-20 13:44:05 / g1-m17 | `tree/g1-m21/f509702370b4c8ee52be2968d990ad89164c33cc49b33a0ad5f217e34d525660` | worker changed 4+/4- lines around dangling.row; fleet (g1-m17) changed 4+/0- lines around dangling.json-file |  |

### source: work/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🧾️json-reach

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🧾️json-reach/🟦️.ts` | install | 1f81cb80 / 12-20 14:03:43 | da881ed1 / 12-20 17:34:11 / g1-server | `tree/g1-m21/1f81cb803d751319ba36efd5453526382ada4d13b5c7f3294c6b7c250d2f4b0d` | worker changed 34+/63- lines around landJsonReachV1, ts, source, node; fleet (g1-server) changed 74+/19- lines around TokenV1, physicalJsonV1, base, file |  |

### source: cts/🦑️repo/🔨️modules/📚️library/🏗️build/🧾️store-receipt/☁️fleet-content

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧾️store-receipt/☁️fleet-content/🟦️.ts` | install | ba48ea24 / 12-20 13:49:12 | 546b8967 / 12-20 17:02:32 / g1-m17 | `tree/g1-m21/ba48ea24b4c69891f3b88da55364d859e84e572b0391e68a2e01535bf4a31576` | worker changed 3+/0- lines around if; fleet (g1-m17) changed 6+/4- lines around policy, blobs, if, digests |  |

### source: po/🔨️modules/📚️library/🏗️build/🧾️store-receipt/☁️fleet-content/🧪️tests

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧾️store-receipt/☁️fleet-content/🧪️tests/🟦️.ts` | install | 63dd6af0 / 12-20 13:50:37 | aecd2415 / 12-20 17:02:32 / g1-m17 | `tree/g1-m21/63dd6af082148917aa0219bc263b6a24e62a4437c3153fc5c1306a54a6f13744` | worker changed 12+/0- lines around a Rust receipt cannot restore a workspace directory, root, mkdirSync, entry; fleet (g1-m17) changed 6+/0- lines around mixed receipts transfer workspace entries without reading or, observed, published, consumer |  |

### source: ramework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧾️store-receipt

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧾️store-receipt/🟨️.d.mts` | install | 6b3fcba3 / 12-20 13:48:30 | d10921c3 / 12-20 15:02:03 / g1-m04 | `tree/g1-m21/6b3fcba3fbef72c95dfa698eb4aea14b835f3f49fdd089f48ee8faa7802682db` | worker changed 5+/4- lines around StoreReceiptEntryV1, RustStoreReaderV1, recordStoreContentV1, verifyStoreReceiptV1; fleet (g1-m04) changed 1+/1- lines around recordStoreContentV1 |  |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧾️store-receipt/🟨️.mjs` | install | 3656cf8e / 12-20 13:49:14 | 2573004d / 12-20 15:02:03 / g1-m04 | `tree/g1-m21/3656cf8efa19053d4896d177889f6415a82b0df04fe498ccf1479a3b6a0c3eba` | worker changed 23+/12- lines around rustPath, if, sorted, withRustEntryV1; fleet (g1-m04) changed 2+/1- lines around recordStoreContentV1, if |  |

### source: /🦑️repo/🔨️modules/📚️library/🏗️build/🧾️store-receipt/🧪️tests/🧫️fixtures

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧾️store-receipt/🧪️tests/🧫️fixtures/rust.json` | install | 624ea581 / 12-20 13:49:46 | c28f0088 / 12-20 15:12:16 / g1-m17 | `tree/g1-m21/624ea5813c3afb34f854a6fdcb60ef241d3e8f349a379549e1c987b7426d559d` | worker changed 8+/12- lines around locator, contents, tampered, directorySha256; fleet (g1-m17) changed 0+/0- lines around data rows |  |

### source: 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🌿️git

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🌿️git/🟦️.ts` | install | 24d80493 / 12-20 14:18:59 | 772a16b9 / 12-20 20:06:03 / g1-server | `tree/g1-m21/24d8049362f6bdc850cd03362f993d7790b325cc4e65e7ba30da10be1f8a2eae` | worker changed 1+/1- lines around data rows; fleet (g1-server) changed 54+/0- lines around CommittedBlobsV1, committedPathsV1, policy, if |  |

## g1-m10

### source: 

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `📜️script.ts` | install | 399bac5b / 12-20 05:58:57 | 0bb1fb6c / 12-20 14:47:59 / g1-m12 | `tree/g1-m10/399bac5b296a1e1821775d1efc97f6f32f586fb0758c8a1e2b3dc2b968fc9d8c` | worker changed 2+/2- lines around if; fleet (g1-m12) changed 15+/3- lines around withRootPlaygroundBirthCapacityV1, request, label, reservation |  |

### source: 🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔖️scheduler/📥️capture

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔖️scheduler/📥️capture/🟦️.ts` | install | 232cf1e7 / 12-20 11:09:03 | a93c2405 / 12-20 17:42:16 / g1-m16 | `tree/g1-m10/232cf1e72553c0206778a52c2cc6f554f47971923bdcb5e2199aa5c4df87a4de` | worker changed 12+/10- lines around maximumLineBytes, maximumExecutables, maximumDiagnostics, captureSchedulerOutputV1; fleet (g1-m16) changed 18+/9- lines around policy, captureSchedulerOutputV1, executables, diagnostic |  |

### source: s/📦️artifacts/🏗️native-build/🎟️admission/🔖️scheduler/📥️capture/🧪️tests

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔖️scheduler/📥️capture/🧪️tests/🔣️.json` | install | c180c9dd / 12-20 11:09:15 | 0e79ad7e / 12-20 17:42:17 / g1-m16 | `tree/g1-m10/c180c9dd26d8cbc69f1f5abb35655d6a10ab7b6ce68c1cc427c87f36ea1760a4` | worker changed 6+/1- lines around stdout, stderr, executables, diagnostics; fleet (g1-m16) changed 1+/1- lines around data rows |  |

### source: 🧰️framework/🔨️modules/🧵️job/⚠️failure/🫴️projection

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🔨️modules/🧵️job/⚠️failure/🫴️projection/🦀️.rs` | install | 19e49b90 / 12-20 09:05:15 | cb865997 / 12-20 13:34:27 / g1-m04 | `tree/g1-m10/19e49b90c220991070c967b498b8c0a2d21509fb76d545f9952d1b981ba791a1` | worker changed 1+/1- lines around data rows; fleet (g1-m04) changed 13+/11- lines around Node, typed_source_fields, Self, view |  |

### source: oducts/💻️os/🔨️modules/🏪️store/📬️one-item-owners/📥️lifted/📬️publication

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📬️one-item-owners/📥️lifted/📬️publication/🦀️.rs` | install | 528ef7ac / 12-20 07:47:56 | 8140e686 / 12-20 13:29:48 / g1-m04 | `tree/g1-m10/528ef7ac9d165223ba8e6643b16d9771c12abce4176d5eb096eee0d0d8a80ad3` | worker changed 1+/1- lines around recover_preparation_native; fleet (g1-m04) changed 5+/4- lines around close_receiving_native, recover_preparation_native, close_receiving_fault_native |  |

### source: /🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🏃️script-runtime/🧪️tests

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🏃️script-runtime/🧪️tests/fleet-reader.test.ts` | install | 3eb03f9f / 12-20 14:19:13 | 4f3be568 / 12-20 15:48:51 / g1-m18 | `tree/g1-m10/3eb03f9fe819e5f91254c8cc64deb220d245269aeee5fc3a055240786dc7f8a9` | worker changed 2+/2- lines around db, row; fleet (g1-m18) changed 1+/1- lines around row |  |

### source: k/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/🧪️tests

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/🧪️tests/compiler-case.json` | install | 53ffdfc5 / 12-20 14:38:12 | e93eb826 / 12-20 18:01:46 / g1-m12 | `tree/g1-m10/53ffdfc52036390c32f5435757b35fc4df010051ccd7a954250c3062d49f285c` | worker changed 8+/0- lines around name, platform, backend, existing; fleet (g1-m12) changed 8+/0- lines around name, platform, backend, existing |  |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/🧪️tests/compiler-case.test.ts` | install | cd1c084a / 12-20 14:38:12 | aa964ad2 / 12-20 18:01:46 / g1-m12 | `tree/g1-m10/cd1c084abcc910e870c3ad2be2a32d3c3a82df06afa698f2ebd25f9e4eeb1d23` | worker changed 5+/5- lines around checkResourceLeaseControl, realpath, oracle, expect; fleet (g1-m12) changed 6+/6- lines around database, checkResourceLeaseControl, realpath, oracle |  |

### source: ts/🦑️repo/🔨️modules/📚️library/🏗️build/🚪️door/🧯️dependency-heal/🧪️tests

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚪️door/🧯️dependency-heal/🧪️tests/🟦️.ts` | install | 774e609c / 12-20 13:14:10 | 41e28d68 / 12-20 16:56:57 / g1-m12 | `tree/g1-m10/774e609c4d657c9ce86afc036259974d438d45ae5379afe24b892b80804f8ed5` | worker changed 3+/26- lines around environment, candidate children inherit only the verified locked bootstra, root, healed; fleet (g1-m12) changed 10+/21- lines around a complete private bootstrap is reused without clearing depe, root, options, first |  |

### source: s/🦑️repo/🔨️modules/📚️library/🏗️build/🚪️door/🧯️dependency-heal/🩹️repair

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚪️door/🧯️dependency-heal/🩹️repair/🟨️.d.mts` | install | 440841f5 / 12-20 13:13:59 | 3f24053c / 12-20 16:48:11 / g1-m11 | `tree/g1-m10/440841f5d0471e6b001e7a329e41359e97c43c7d2f95f19b4d90d45b0db54dcc` | worker changed 1+/1- lines around data rows; fleet (g1-m11) changed 1+/1- lines around data rows |  |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚪️door/🧯️dependency-heal/🩹️repair/🟨️.mjs` | install | 5f8e8c5f / 12-20 13:13:59 | 508df993 / 12-20 16:41:11 / g1-m03 | `tree/g1-m10/5f8e8c5f06b3de4d7da2b33a9a8df2d4fcfeef3ea1c15b7f7cd12a0897393ab0` | worker changed 3+/3- lines around base, seen; fleet (g1-m03) changed 9+/5- lines around dependencyHealChildEnvironmentV1, contract, if, directory |  |

## g1-m17

### source: 🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🔒️lock-settle/🧬️schema

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🔒️lock-settle/🧬️schema/🔣️.json` | install | cbba417b / 12-20 18:16:45 | 0105b776 / 12-20 17:46:43 / g1-server | `tree/g1-m17/cbba417bbdc922f5c353061ee451558d3993be638406f444ef5ab1a8af537062` | worker changed 4+/11- lines around scopeRefused, ScopeFallbackReason, type, enum; fleet (g1-server) changed 0+/0- lines around data rows |  |

### source: 🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔖️scheduler/📥️capture

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔖️scheduler/📥️capture/🟦️.ts` | install | 9059fcad / 12-20 10:52:05 | a93c2405 / 12-20 17:42:16 / g1-m16 | `tree/g1-m17/9059fcadf2d0e16dd3929ca2a3e125ac3d41a2c8666f5b229980e792d7240800` | worker changed 10+/11- lines around protocol, captureSchedulerOutputV1, diagnostic, output; fleet (g1-m16) changed 18+/9- lines around policy, captureSchedulerOutputV1, executables, diagnostic |  |

### source: s/📦️artifacts/🏗️native-build/🎟️admission/🔖️scheduler/📥️capture/🧪️tests

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔖️scheduler/📥️capture/🧪️tests/🟦️.test.ts` | install | ad387801 / 12-20 10:51:41 | caeb0a9c / 12-20 17:42:17 / g1-m16 | `tree/g1-m17/ad38780185c3d647aab9cc056322d521f4194648a85e89cd3cb72b0d90503658` | worker changed 11+/9- lines around stream, captures compiler executables and bounded diagnostics from b, result, expect; fleet (g1-m16) changed 23+/6- lines around stream, scheduler capture drains bounded Cargo records and rejects a, db, row |  |

### source: odules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🪶️sparse

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🪶️sparse/🟦️.ts` | install | 3a5ba909 / 12-20 09:45:43 | ceb0cc2d / 12-20 15:33:35 / g1-m13 | `tree/g1-m17/3a5ba90903530cb8fc90dffe0fe37b33b83491da3037cc76e51a8c487c455065` | worker changed 5+/2- lines around nativeImageSparseGrowHostShortV1; fleet (g1-m13) changed 2+/2- lines around nativeImageSparseGrowHostShortV1 |  |

### source: 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🟦️.ts` | install | 21575cee / 12-20 15:15:00 | 766ebd5a / 12-20 17:14:22 / g1-m02 | `tree/g1-m17/21575cee960027d39e85298979bfb5e2d4d3f056804b6c994ae7c3e803d00739` | worker changed 44+/49- lines around settleAbsentNativeStorageChildV1, requireNoNestedNativeJournalV1, JournalMutationObserver, storageCustodyV1; fleet (g1-m02) changed 33+/5- lines around JournalGrantRefusal, storageCustodyV1, resource, lease |  |

### source: les/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🟦️.ts` | install | 655ce428 / 12-20 14:44:55 | f93b1d9c (transient, reverted) / 12-20 18:01:48 / g1-m02 | `tree/g1-m17/655ce428e367afa8e8e3e5c8064183dac229d201ac3f2147ae15ba1aa849e9b4` | worker changed 4+/18- lines around loadFundedRetirementV1, name, import, fundedRetirementProtocolV1; fleet (g1-m02) changed 68+/23- lines around loadFundedRetirementV1, name, captureNativeImageBodyCommandV1, recoverUnpublishedNativeAttachmentV1 |  |

### source: 🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/⚠️diagnostic

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/⚠️diagnostic/🦀️.rs` | install | ae693be6 / 12-20 11:24:28 | 53144291 / 12-20 13:52:42 / g1-m14 | `tree/g1-m17/ae693be6e5a10317ea697cf3f7dc9ef47cb89706c942847ee7dd44cd716af5f8` | worker changed 6+/3- lines around terminal_is_empty, is_unstarted, owns_nothing_else, drop; fleet (g1-m14) changed 145+/287- lines around RetainedDiagnosticPart, RETAINED_DIAGNOSTIC_PARTS, RetainedDiagnosticSpec, uses_slot |  |

### source: oducts/💻️os/🔨️modules/🏪️store/📬️one-item-owners/📥️lifted/📬️publication

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📬️one-item-owners/📥️lifted/📬️publication/🦀️.rs` | install | 528ef7ac / 12-20 07:02:06 | 8140e686 / 12-20 13:29:48 / g1-m04 | `tree/g1-m17/528ef7ac9d165223ba8e6643b16d9771c12abce4176d5eb096eee0d0d8a80ad3` | worker changed 1+/1- lines around recover_preparation_native; fleet (g1-m04) changed 5+/4- lines around close_receiving_native, recover_preparation_native, close_receiving_fault_native |  |

### source: ️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/✏️artifact-editor-trait

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/✏️artifact-editor-trait/🦀️.rs` | install | 1535a953 / 12-20 11:45:50 | 5b17ea9c / 12-20 16:45:34 / g1-m16 | `tree/g1-m17/1535a95380f8d0496da96290c884c635093790ffa88933c9f2241054748e46a6` | worker changed 1+/1- lines around data rows; fleet (g1-m16) changed 13+/0- lines around original_archive_media_type, begin_original_archive_media, _target, _receiver |  |

### source: ️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/🖊️editor-app

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/🖊️editor-app/🦀️.rs` | install | 297357b5 / 12-20 11:45:07 | 4c45d26f / 12-20 16:45:34 / g1-m16 | `tree/g1-m17/297357b52b8a2820288d2b44a8e3a03b42352f8dfe93a28fe1efda01384e2f2c` | worker changed 1+/0- lines around data rows; fleet (g1-m16) changed 12+/0- lines around original_archive_media_type, E, begin_original_archive_media, target |  |

### source: 🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🦀️.rs` | install | 05aa18e9 / 12-20 14:59:32 | fcb50b3a / 12-20 18:06:58 / g1-server | `tree/g1-m17/05aa18e9772890531e1ec94b4ad578bb4e342b67497bebc2c1312787a6ad451b` | worker changed 2+/3- lines around data rows; fleet (g1-server) changed 3+/5- lines around build_request |  |

### source: brary/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/📐️policy

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/📐️policy/🟦️.ts` | install | edafeced / 12-20 20:13:50 | 539d59ce / 12-20 19:40:26 / g1-server | `tree/g1-m17/edafeceda2fb5329c07a93eb03567d5379c8a7e6be128524d8506798fa880cd8` | worker changed 55+/44- lines around RemoteRetainedSourceRequestV1, RemoteOperationRequestV1, RemoteArtifactV1, RemoteOperationResultV1; fleet (g1-server) changed 0+/0- lines around data rows |  |

### source: ibrary/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧪️tests

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧪️tests/🐍️.py` | install | d4b7aa09 / 12-20 13:04:35 | a5f437e9 / 12-20 16:57:27 / g1-m12 | `tree/g1-m17/d4b7aa09397650af22c0b47e3dc7aa48a14841b917658db393bcab1db8aa5066` | worker changed 3+/3- lines around rows; fleet (g1-m12) changed 7+/9- lines around add, rows, remote |  |

### source: brary/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧬️schema

| path | scope | worker sha / time | fleet sha / time / writer | saved copy | difference | delete verdict |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧬️schema/🔣️.json` | install | 1a5777af / 12-20 20:13:39 | 4bdbbed8 / 12-20 17:57:17 / g1-server | `tree/g1-m17/1a5777af014a923157cd8aff9319973284262e27d20685ac78b494426574e7f4` | worker changed 20+/60- lines around SafeSchedulerRefusal, required, maximumArtifactFiles, maximumArtifactBytes; fleet (g1-server) changed 0+/0- lines around data rows |  |

