# 💥️ `Drop` impls that assert when an owner is still held (`reached Drop before`, `dropped before …`)

220 sites (framework and CAD, tests left out). Found by text search; "side" is judged from the folder, not traced. A guest-side site can stop the editor if any path drops the owner early: an error return (`?`), a refused publication, a cancelled or closed job. Only the sites marked "retires itself" were read; for every other one reachability by a user action is **not established**.

| # | side | owner | retires itself first | message | place |
| - | - | - | - | - | - |
| 1 | guest | `TimeTravelDiscardCursor` | no | original Discard custody dropped before admitted terminal closure | `🔨️modules/⏪️time-travel/🎮️decision/🗑️discard/🦀️.rs:120` |
| 2 | guest | `OriginalFixedSlotPages` | no | original slot pages dropped before paid close | `🔨️modules/⏳️async/🎰️slots/📄️pages/🦀️.rs:15` |
| 3 | guest | `-` | no | <T> {     state: Arc<Mutex<State<T>>>, }  /// 🚫️ [`Sender`] dropped before sending — the value is gone for goo | `🔨️modules/⏳️async/🪢️oneshot/🦀️.rs:28` |
| 4 | guest | `FaultWireCursor` | no | Fault wire cursor reached Drop before its original metadata retirement | `🔨️modules/⚠️diagnostic/📤️wire/👣️cursor/🦀️.rs:139` |
| 5 | guest | `PagedUtf8AppendCursor` | no | native UTF-8 append cursor dropped before exact closure | `🔨️modules/🌱️value/📦️paged/🎮️append/🦀️.rs:146` |
| 6 | guest | `SnapshotReadLeaseRegistry` | no | snapshot read lease registry reached Drop before every exact owner was returned and retired: {} of {SNAPSHOT_R | `🔨️modules/🌱️value/📸️snapshot/🔒️registry/🦀️.rs:504` |
| 7 | guest | `CloneBacking` | no | retained cursor backing reached Drop before paid release | `🔨️modules/🌱️value/🧬️retained-clone/⚙️engine/📦️allocation/🦀️.rs:59` |
| 8 | guest | `StringCursor` | no | string clone dropped before original owner closure | `🔨️modules/🌱️value/🧬️retained-clone/⚙️engine/🔤️string/🦀️.rs:67` |
| 9 | guest | `RetainedOwnedProjection` | no | owned projection reached Drop before exact alias closure | `🔨️modules/🌱️value/🧬️retained-clone/🔗️projection/🦀️.rs:72` |
| 10 | guest | `RetainedRecordRow` | no | retained record row reached Drop before paid release | `🔨️modules/🌱️value/🧬️retained-clone/🧬️contract/🏗️record-cursor/🦀️.rs:35` |
| 11 | guest | `VecCursor` | no | vector clone dropped before original owner closure | `🔨️modules/🌱️value/🧬️retained-clone/🧬️contract/📚️vec-cursor/🦀️.rs:159` |
| 12 | guest | `ArrayCursor` | no | array clone dropped before original owner closure | `🔨️modules/🌱️value/🧬️retained-clone/🧬️contract/🧮️array-cursor/🦀️.rs:140` |
| 13 | guest | `RetainedRecordBodyCursor` | no | retained record-body cursor reached Drop before terminal-empty close | `🔨️modules/🎒️pack/🌱️value/🛬️decode/📜️record-body-cursor/🦀️.rs:622` |
| 14 | guest | `RetainedValueCursor` | no | retained value cursor reached Drop before terminal-empty close | `🔨️modules/🎒️pack/🌱️value/🛬️decode/🧭️value-cursor/🦀️.rs:634` |
| 15 | guest | `RetainedPackAnchorCursor` | no | retained pack anchors reached Drop before handback or close | `🔨️modules/🎒️pack/📐️format/🎮️retained/⚓️catalog-and-anchor-cursors/🦀️.rs:241` |
| 16 | guest | `RetainedPackSourceCursor` | no | retained canonical pack source reached Drop before terminal-empty close | `🔨️modules/🎒️pack/📐️format/🎮️retained/🚰️source-cursor/🦀️.rs:228` |
| 17 | guest | `RetainedPackSegmentCursor` | no | retained segment cursor reached Drop before terminal-empty close | `🔨️modules/🎒️pack/📐️format/🎮️retained/🧱️segment-and-varint-cursors/🦀️.rs:495` |
| 18 | guest | `RetainedPackSymbolTable` | no | retained symbol table reached Drop before terminal-empty close | `🔨️modules/🎒️pack/📐️format/🗂️catalog/🗃️symbol-table/🦀️.rs:370` |
| 19 | guest | `RetainedPackCatalogCursor` | no | retained pack catalog reached Drop before handback or terminal-empty close | `🔨️modules/🎒️pack/📐️format/🗂️catalog/🧭️catalog-cursor/🦀️.rs:670` |
| 20 | guest | `ArtifactCanonicalJsonTreeWireCursor` | no | original canonical wire dropped before complete paid source and partial output closure | `🔨️modules/🎒️pack/🔤️json/🛫️encode/🧭️tree/📨️wire/🦀️.rs:123` |
| 21 | guest | `OriginalActorContext` | no | original actor context reached Drop before paid authority retirement | `🔨️modules/🎭️actor/🎟️retained-turn/🎟️context/🦀️.rs:162` |
| 22 | guest | `OriginalActorContextSlot` | no | original guest context slot reached Drop before funded context closure | `🔨️modules/🎭️actor/🎟️retained-turn/🎟️context/🦀️.rs:259` |
| 23 | guest | `OriginalActorParkedTurn` | no | original parked Actor turn dropped before its issuing receipt returned | `🔨️modules/🎭️actor/🎟️retained-turn/💼️job/⏸️park/🦀️.rs:56` |
| 24 | guest | `OriginalActorParkedReturn` | no | original Actor reply dropped before actual issuer transfer and paid source return | `🔨️modules/🎭️actor/🎟️retained-turn/💼️job/⏸️park/🦀️.rs:74` |
| 25 | guest | `OriginalJobTurnLoan` | no | original job crossing dropped before its actual returned work receipt | `🔨️modules/🎭️actor/🎟️retained-turn/💼️job/📥️source/🦀️.rs:38` |
| 26 | guest | `OriginalJobSourceCursor` | no | original job crossing source dropped before its paid guest acknowledgement and source closure | `🔨️modules/🎭️actor/🎟️retained-turn/💼️job/📥️source/🦀️.rs:102` |
| 27 | guest | `OriginalJobSourceWireCursor` | no | original source wire dropped before guest acknowledgement and paid closure | `🔨️modules/🎭️actor/🎟️retained-turn/💼️job/📦️transport/📥️source/🦀️.rs:56` |
| 28 | guest | `OriginalActorInput` | no | original Host input reached Drop before its receiving owner transferred it | `🔨️modules/🎭️actor/🎟️retained-turn/🦀️.rs:108` |
| 29 | guest | `OperationDiagnosticPublication` | no | operation diagnostics reached Drop before exact ACK and original retirement | `🔨️modules/🎭️actor/🖼️wire-turn/⚠️diagnostic/🦀️.rs:80` |
| 30 | guest | `ResultPageDelivery` | no | original wire descriptor reached Drop before funded receiver closure | `🔨️modules/🎭️actor/🖼️wire-turn/📬️typed-operation/📣️delivery/🦀️.rs:33` |
| 31 | guest | `ResultPageWireReceiver` | no | native wire receiving reached Drop before original source and partial destination closed | `🔨️modules/🎭️actor/🖼️wire-turn/📬️typed-operation/📥️receiving/🦀️.rs:34` |
| 32 | guest | `TypedOperationResultPage` | no | typed result page reached Drop before funded original or receiver closure | `🔨️modules/🎭️actor/🖼️wire-turn/📬️typed-operation/🦀️.rs:178` |
| 33 | guest | `ErasedToolJob` | no | original erased job dropped before paid physical Box retirement | `🔨️modules/🎯️action-bus/🦀️.rs:427` |
| 34 | guest | `DeflateRetainedCursor` | no | retained deflate cursor reached Drop before terminal-empty close | `🔨️modules/📡️replication/⚙️codec/🦀️.rs:662` |
| 35 | guest | `MutationMessageLedgerRetirement` | no | diagnostic ledger reached Drop before exact physical ownership retirement | `🔨️modules/📡️replication/🎮️mutation/📨️messages/♻️retire/🦀️.rs:163` |
| 36 | guest | `EditMessageLedgerRetirement` | no | nested edit diagnostics reached Drop before exact physical ownership retirement | `🔨️modules/📡️replication/🎮️mutation/📨️messages/♻️retire/🦀️.rs:218` |
| 37 | guest | `ArtifactMessageComposeCursor` | no | borrowed diagnostic cursor dropped before exact ownership closure | `🔨️modules/📡️replication/🎮️mutation/📨️messages/🧵️compose/🦀️.rs:335` |
| 38 | guest | `FixedCommandPageRetirement` | no | original command page dropped before funded release | `🔨️modules/📡️replication/📡️wire/🎮️command/📥️ingress/📄️command-page-behavior/🦀️.rs:38` |
| 39 | guest | `MutationDagFixedSlots` | no | fixed causal slots reached Drop before every exact nested owner was detached | `🔨️modules/📡️replication/🔗️causal/🦀️.rs:393` |
| 40 | guest | `MutationDag` | no | mutation dag reached Drop before every exact envelope and identity owner was cursor-retired | `🔨️modules/📡️replication/🔗️causal/🦀️.rs:422` |
| 41 | guest | `Mesh3dResourceReceiving` | no | native mesh receiver dropped before original paid source and destination close | `🔨️modules/🖱️ui/🎬️scene/📐️math/📦️resource/📥️receiving/🦀️.rs:40` |
| 42 | guest | `Mesh3dResourceOwner` | no | original native mesh resource dropped before paid close | `🔨️modules/🖱️ui/🎬️scene/📐️math/📦️resource/🦀️.rs:124` |
| 43 | guest | `Mesh3dResourceLoan` | no | original native mesh resource loan dropped before paid return | `🔨️modules/🖱️ui/🎬️scene/📐️math/📦️resource/🦀️.rs:128` |
| 44 | guest | `Mesh3dOwner` | no | mesh owner dropped before admitted terminal retirement | `🔨️modules/🖱️ui/🎬️scene/📐️math/🕸️mesh/🧱️mesh-owner/🦀️.rs:264` |
| 45 | guest | `World3dMeshReceiving` | no | mesh receiver dropped before paid close | `🔨️modules/🖱️ui/🎬️scene/📐️mesh-record-order/🤝️receiving.rs:144` |
| 46 | guest | `World3dPagedMeshWriter` | no | mesh writer dropped before paid close or donation | `🔨️modules/🖱️ui/🎬️scene/📐️mesh-record-order/🧱️writer.rs:118` |
| 47 | guest | `UiPresentedTreeLoan` | no | accepted tree loan reached Drop before original paid return | `🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚙️engine/🪟️surfaces/🗂️surface-registry-ingress-and-lanes/🦀️.rs:20` |
| 48 | guest | `ClipboardIoJob` | no | original clipboard owner reached Drop before funded closure | `🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🏃️host/🦀️.rs:307` |
| 49 | guest | `EngineRasterBuild` | no | original EngineCanvas GPU build dropped before exact retirement | `🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🖍️draw/🎮️execution/🎬️canvas/🦀️.rs:19` |
| 50 | guest | `NativeClipboardJob` | no | original clipboard owner reached Drop before funded closure | `🔨️modules/🖱️ui/🖥️host/🪟️window/🖱️metrics-cursor-and-clipboard/🦀️.rs:237` |
| 51 | guest | `UiNativeRenderBundle` | no | native render bundle dropped before paid donation or close | `🔨️modules/🖱️ui/🧠️runtime/🎭️present/📦️resources/♻️retirement.rs:133` |
| 52 | guest | `UiNativeMeshReceiving` | no | original mesh receiving reached Drop before destination and source closure | `🔨️modules/🖱️ui/🧠️runtime/🎭️present/📦️resources/📤️transport/📨️message/🦀️.rs:100` |
| 53 | guest | `UiNativeResourceLoans` | no | native resource loans dropped before original paid return | `🔨️modules/🖱️ui/🧠️runtime/🎭️present/📦️resources/🤝️loans/🦀️.rs:200` |
| 54 | guest | `UiNativeResources` | no | component native resources dropped before original paid close | `🔨️modules/🖱️ui/🧠️runtime/🎭️present/📦️resources/🦀️.rs:118` |
| 55 | guest | `OriginalBuiltTreeRetirement` | no | original built tree dropped before full paid closure | `🔨️modules/🖱️ui/🧬️contract/🏗️builder/♻️retirement/🎟️original/🦀️.rs:79` |
| 56 | guest | `UiTextNativeReceiver` | no | UI text receiving reached Drop before funded closure | `🔨️modules/🖱️ui/🧬️contract/🔤️text/🛬️receive/🦀️.rs:92` |
| 57 | guest | `CanvasPathRetirement` | no | Canvas path cursor dropped before funded original backing release | `🔨️modules/🖼️canvas/♻️retirement/➰️path/🦀️.rs:82` |
| 58 | guest | `CanvasStrokeRetirement` | no | Canvas Stroke cursor dropped before funded original closure | `🔨️modules/🖼️canvas/♻️retirement/🖊️stroke/🦀️.rs:104` |
| 59 | guest | `RetainedInflateHistory` | no | retained inflate history reached Drop before exact physical release | `🔨️modules/🗜️deflate/🧱️inflate-state/🦀️.rs:193` |
| 60 | guest | `OriginalOwnedCallerTurn` | no | owned original turn reached Drop before its paid source loan return | `🔨️modules/🧵️job/⏱️context/⏸️park/🦀️.rs:73` |
| 61 | guest | `OriginalOwnedCallerReturn` | no | owned async reply reached Drop before original transfer and paid source return | `🔨️modules/🧵️job/⏱️context/⏸️park/🦀️.rs:103` |
| 62 | guest | `OriginalCallerChildSource` | no | original child source reached Drop before all original births and upstream source loan returned | `🔨️modules/🧵️job/⏱️context/🎟️source/👶️child/🦀️.rs:59` |
| 63 | guest | `OriginalChildTurnReturn` | no | original child semantic return reached Drop before admitted extraction or whole granted retirement | `🔨️modules/🧵️job/⏱️context/🎟️source/👶️child/🦀️.rs:66` |
| 64 | guest | `OriginalCallerSourceParent` | no | original source parent reached Drop before paid child return and physical roots closure | `🔨️modules/🧵️job/⏱️context/🎟️source/🦀️.rs:170` |
| 65 | guest | `OriginalCallerSourceLoan` | no | original static source loan reached Drop before paid borrowed-parent return | `🔨️modules/🧵️job/⏱️context/🎟️source/🦀️.rs:204` |
| 66 | guest | `StepContextOwner` | no | step context owner dropped before its original ledger was returned | `🔨️modules/🧵️job/⏱️context/📦️owner/🦀️.rs:54` |
| 67 | guest | `OriginalCallerCapture` | no | original partial caller capture reached Drop before paid alias return | `🔨️modules/🧵️job/⏱️context/📸️capture/🦀️.rs:21` |
| 68 | guest | `CapturedOriginalCaller` | no | captured original caller reached Drop before paid alias return | `🔨️modules/🧵️job/⏱️context/📸️capture/🦀️.rs:31` |
| 69 | guest | `OriginalCallerTurn` | no | original caller turn reached Drop before exact receipt receiving | `🔨️modules/🧵️job/⏱️context/📸️capture/🦀️.rs:46` |
| 70 | guest | `OriginalWorkerJobAdmission` | no | worker admission reached Drop before its genuine paid close | `🔨️modules/🧵️job/👷️worker/🎟️authority/🚪️admission/🦀️.rs:38` |
| 71 | guest | `OriginalBatchSessionErasure` | no | original Batch erasure reached Drop before paid return and header retirement | `🔨️modules/🧵️job/👷️worker/🔀️erasure/🦀️.rs:91` |
| 72 | guest | `ErasedBatchJobSession` | no | erased original Batch reached Drop before paid physical retirement | `🔨️modules/🧵️job/👷️worker/🔀️erasure/🦀️.rs:119` |
| 73 | guest | `WorkerJobSessionAdmission` | no | worker session admission reached Drop before its same-source paid close | `🔨️modules/🧵️job/👷️worker/🚪️session-admission/🦀️.rs:76` |
| 74 | guest | `RetainedFaultPublication` | no | fault publication reached Drop before its original physical retirement | `🔨️modules/🧵️job/📬️outcome/📤️publication/⚠️fault/🦀️.rs:78` |
| 75 | guest | `RetainedJobPublication` | no | publication reached Drop before original physical retirement | `🔨️modules/🧵️job/📬️outcome/📤️publication/🦀️.rs:85` |
| 76 | guest | `JobPayloadAuthority` | no | original payload authority reached Drop before separate paid ledger closure | `🔨️modules/🧵️job/📬️outcome/📦️builder/🦀️.rs:36` |
| 77 | guest | `RetainedPayloadBuilder` | no | original payload builder reached Drop before physical closure and in-place metadata removal | `🔨️modules/🧵️job/📬️outcome/📦️builder/🦀️.rs:166` |
| 78 | guest | `FixedOperationRegistry` | no | fixed operation registry reached Drop before every exact owner was terminal-empty | `🔨️modules/🧵️job/🗄️registry/🦀️.rs:193` |
| 79 | host or page side | `World3dState` | no | World3dState reached Drop before retained dynamic owners reached terminal empty | `♾️infinite/🌍️world/🎛️host/🦀️.rs:290` |
| 80 | host or page side | `World3dBuildContext` | no | original world resources dropped before paid close | `♾️infinite/🌍️world/🗃️model/🎒️prepared-resources/🦀️.rs:448` |
| 81 | host or page side | `WorldDynamicRegistry` | no | world dynamic registry reached Drop before its exact terminal-empty witness | `♾️infinite/🌍️world/🗃️model/🗂️registries/🦀️.rs:283` |
| 82 | host or page side | `WorldDrawDraft` | no | WorldDrawDraft reached Drop before every admitted instance reached its terminal handback | `♾️infinite/🌍️world/🗃️model/🗂️registries/🦀️.rs:460` |
| 83 | host or page side | `WorldDrawRebuildCursor` | no | WorldDrawRebuildCursor reached Drop before every draft, instance, output, and staged draw reached terminal han | `♾️infinite/🌍️world/🗃️model/🗂️registries/🦀️.rs:562` |
| 84 | host or page side | `WorldDrawRegistry` | no | world draw registry reached Drop before its exact terminal-empty witness | `♾️infinite/🌍️world/🗃️model/🗂️registries/🦀️.rs:601` |
| 85 | host or page side | `WorldPlaceholderMeshCursor` | no | placeholder mesh cursor reached Drop before its exact authority witness | `♾️infinite/🌍️world/🧩️components/🪄️placeholder-mesh-and-gumball/🦀️.rs:623` |
| 86 | host or page side | `WorldFaceOverlayMeshCursor` | no | face overlay mesh cursor reached Drop before its exact authority witness | `♾️infinite/🌍️world/🧩️components/🫧️face-overlay-and-fit/🦀️.rs:570` |
| 87 | host or page side | `WorldTerrainMeshCursor` | no | terrain mesh cursor reached Drop before its exact page/source witness | `♾️infinite/🌍️world/🧱️scene/🏔️environment-and-terrain/🦀️.rs:464` |
| 88 | host or page side | `WorldAssetFetchOwner` | no | WorldAssetFetchOwner reached Drop before every response page and request string reached terminal handback | `♾️infinite/🌍️world/🧱️scene/📡️asset-io/🦀️.rs:282` |
| 89 | host or page side | `WorldAssetIoAuthority` | no | WorldAssetIoAuthority reached Drop before every request claim reached terminal handback | `♾️infinite/🌍️world/🧱️scene/📡️asset-io/🦀️.rs:781` |
| 90 | guest | `FlowTraceCursor` | no | Original Flow trace dropped before paid owner closure | `🌊️flow/🕸️wasm/🎞️actions-b/📤️drawing-export-and-snapshots/🔍️trace/🦀️.rs:69` |
| 91 | guest | `EvaluationExternalCompletion` | no | original external result dropped before terminal-empty | `🌊️flow/🧩️extensions/🕸️wasm/📨️result/🦀️.rs:45` |
| 92 | guest | `EvaluationInputPreparation` | no | evaluation input candidate dropped before terminal-empty | `🌊️flow/🧩️extensions/🕸️wasm/🧰️input-preparation-and-envelope-source/🦀️.rs:172` |
| 93 | guest | `ArtifactHistoryLedger` | no | artifact history ledger reached Drop before every exact entry owner was retired | `🌿️vcs/🗃️history-ledger/🦀️.rs:878` |
| 94 | guest | `SourceIterator` | no | original source iterator reached Drop before physical backing retirement | `🏪️store/♻️retirement/📦️backing/🦀️.rs:135` |
| 95 | guest | `PagedSourceIterator` | no | original paged source dropped before controlled page retirement | `🏪️store/♻️retirement/📦️backing/🦀️.rs:188` |
| 96 | guest | `-` | no | terminal shell reached Drop before ... detached every nested owner | `🏪️store/✉️envelope/🦀️.rs:219` |
| 97 | guest | `ArtifactEnvelope` | no | artifact envelope terminal shell reached Drop before its app-owned bounded retirement authority detached every | `🏪️store/✉️envelope/🦀️.rs:319` |
| 98 | guest | `RetainedConfigStoreHydration` | no | retained config hydration reached Drop before exact handoff or bounded retirement | `🏪️store/🎚️config/📥️retained/🧹️hydration-retirement-drop-and-completion/🦀️.rs:293` |
| 99 | guest | `ArtifactStoreOneItemSealer` | no | canonical edit sealer dropped before exact owners were transferred or retired | `🏪️store/🎮️one-item/📬️publication/📥️lifted/🧵️canonical-edit/🦀️.rs:511` |
| 100 | guest | `ArtifactStoreInitializationRuntime` | no | artifact store initialization runtime reached Drop before exact store construction or retained rejection clean | `🏪️store/🏗️initialization/🏃️runtime/📥️lifted/🏪️store/🦀️.rs:582` |
| 101 | guest | `ArtifactStoreCursorDisposer` | no | artifact store cursor disposer reached Drop before terminal-empty ownership | `🏪️store/🏗️initialization/🏠️owners/📥️lifted/🏪️store/🦀️.rs:221` |
| 102 | guest | `DocumentStoreOwners` | no | document catalog reached Drop before exact handoff or controlled retirement | `🏪️store/🏗️initialization/🏠️owners/🦀️.rs:599` |
| 103 | guest | `ArtifactStoreReplayInitializer` | no | replay initializer reached Drop before exact candidate handoff or retained rejection close | `🏪️store/🏗️initialization/🔁️replay/🦀️.rs:1031` |
| 104 | guest | `ArtifactReplayInverseSettlement` | no | inverse publication dropped before original staged roots and mutation issuers closed | `🏪️store/📒️ledger/🏁️publication/↩️inverse/🦀️.rs:47` |
| 105 | guest | `ArtifactStoreEditRetirement` | no | artifact store edit retirement reached Drop before every original typed owner and backing allocation closed | `🏪️store/📒️ledger/📥️lifted/🔗️read/🦀️.rs:81` |
| 106 | guest | `ArtifactStoreHistoryMetadataRetirement` | no | artifact store history metadata retirement reached Drop before every nested owner was terminal-empty | `🏪️store/📒️ledger/📥️lifted/🔗️read/🦀️.rs:181` |
| 107 | guest | `ArtifactEditMessageLedgerRetirement` | no | original message ledger reached Drop before every backing array was physically released | `🏪️store/📒️ledger/📨️messages/🦀️.rs:187` |
| 108 | guest | `ArtifactEditMessageLedgerRejected` | no | rejected artifact edit-message authority reached Drop before every exact payload owner was cursor-retired: {} | `🏪️store/📒️ledger/📨️messages/🦀️.rs:596` |
| 109 | guest | `ArtifactEditMessageLedger` | no | artifact edit-message fixed ledger reached Drop before every exact payload owner was cursor-retired | `🏪️store/📒️ledger/📨️messages/🦀️.rs:602` |
| 110 | guest | `ArtifactStorePendingReportRetirement` | no | artifact store pending-report retirement reached Drop before its exact terminal-empty witness | `🏪️store/📒️ledger/🦀️.rs:503` |
| 111 | guest | `ArtifactEnvelopeCompletedRecordOwner` | no | completed envelope owner reached Drop before its original record and factories were empty | `🏪️store/📦️codec/🧬️owned-schema/🎫️completed-record-registry-and-completion/🦀️.rs:151` |
| 112 | guest | `ArtifactEnvelopeCompletedRecordRegistryState` | no | completed envelope registry reached Drop before every exact record owner was consumed or cursor-retired | `🏪️store/📦️codec/🧬️owned-schema/🎫️completed-record-registry-and-completion/🦀️.rs:173` |
| 113 | guest | `-` | no | artifact envelope decode authority reached Drop before terminal publication or retained close | `🏪️store/📦️codec/🧬️owned-schema/📄️decode-page-state-and-authority/🦀️.rs:559` |
| 114 | guest | `ArtifactEnvelopeFreshVcsAuthority` | no | fresh VCS authority reached Drop before every nested owner was published or cursor-retired | `🏪️store/📦️codec/🧬️owned-schema/🔬️fresh-vcs-active-and-verifier/🦀️.rs:216` |
| 115 | guest | `ArtifactEnvelopeDecodeRejected` | no | artifact envelope decode rejection reached Drop before every exact page owner was cursor-retired | `🏪️store/📦️codec/🧬️owned-schema/🚫️decode-rejections-and-erased-retirement/🦀️.rs:141` |
| 116 | guest | `ArtifactEnvelopeUnadmittedDecodeRejected` | no | unadmitted envelope decode rejection reached Drop before every exact owner was cursor-retired | `🏪️store/📦️codec/🧬️owned-schema/🚫️decode-rejections-and-erased-retirement/🦀️.rs:229` |
| 117 | guest | `OwnedSchemaBoundedArrayAuthority` | no | bounded history array reached Drop before every exact entry owner was taken or cursor-retired | `🏪️store/📦️codec/🧬️owned-schema/🧮️decode-owner-bundle-and-bounded-array-authority/🦀️.rs:341` |
| 118 | guest | `ArtifactRepositoryHistoryEntryAuthority` | no | repository history entry authority reached Drop before exact terminal ownership | `🏪️store/📦️codec/🧬️owned-schema/🧱️fields/📥️lifted/🧬️owned-schema/🎟️field-decoder-registry-and-empty-array-authority/🦀️.rs:96` |
| 119 | guest | `ArtifactEnvelopeFieldDecoderRegistryState` | no | artifact envelope field registry reached Drop before every exact decoder owner was terminal-empty | `🏪️store/📦️codec/🧬️owned-schema/🧱️fields/📥️lifted/🧬️owned-schema/🎟️field-decoder-registry-and-empty-array-authority/🦀️.rs:177` |
| 120 | guest | `ArtifactEnvelopeReturnedFieldDecoder` | no | returned artifact envelope field decoder reached Drop before its terminal-empty witness | `🏪️store/📦️codec/🧬️owned-schema/🧱️fields/📥️lifted/🧬️owned-schema/🎟️field-decoder-registry-and-empty-array-authority/🦀️.rs:415` |
| 121 | guest | `ArtifactOwnedSprMutationArrayAuthority` | no | SPR mutation array reached Drop before every exact mutation owner was published or cursor-retired | `🏪️store/📦️codec/🧬️owned-schema/🧱️fields/📥️lifted/🧬️owned-schema/🧰️owned-spr-mutation-target-and-array-authority/🦀️.rs:352` |
| 122 | guest | `ArtifactOwnedSprEditAuthority` | no | SPR edit decode reached Drop before exact publication or bounded retirement | `🏪️store/📦️codec/🧬️owned-schema/🧱️fields/📥️lifted/🧬️owned-schema/🧵️owned-spr-edit-authority-and-history-decoder/🦀️.rs:351` |
| 123 | guest | `ArtifactEnvelopeFreshFieldDecoder` | no | fresh envelope field decoder reached Drop before its completed record or rejected owners reached terminal empt | `🏪️store/📦️codec/🧬️owned-schema/🧷️fresh-record-target-and-field-decoder/🦀️.rs:468` |
| 124 | guest | `MemberStoreOneItemPublication` | no | member publication reached Drop before exact member, reservation, and candidate retirement | `🏪️store/📬️one-item-owners/📥️lifted/📬️publication/🦀️.rs:182` |
| 125 | guest | `ArtifactReplayPreparationRetirement` | no | history operation preparation retirement dropped before terminal-empty ownership | `🏪️store/🔁️replay/🎮️operation/🦀️.rs:286` |
| 126 | guest | `ArtifactStoreStringVectorRetirement` | no | artifact store string-vector retirement reached Drop before its exact terminal-empty witness | `🏪️store/🔁️replay/📥️lifted/🔗️read/🦀️.rs:100` |
| 127 | guest | `ArtifactHistoryReadRetirement` | no | history read retirement dropped before its exact terminal witness | `🏪️store/🔗️read/📖️derived-snapshots-replays-and-history-read-plan/🦀️.rs:502` |
| 128 | guest | `SnapshotReadRegistryAliasRetirement` | no | original registry alias retirement dropped before funded terminal custody | `🏪️store/🔗️read/🔒️registry/♻️retirement/🦀️.rs:57` |
| 129 | guest | `ArtifactStoreEnvelopeRetirement` | no | whole envelope reached Drop before every original VCS, message backing, metadata and factory owner closed | `🏪️store/🔗️read/🗑️envelope-genesis-and-displaced-snapshot-retirements/🦀️.rs:71` |
| 130 | guest | `ArtifactStoreDisplacedRetirements` | no | artifact store displaced-owner authority reached Drop before bounded retirement completed | `🏪️store/🔗️read/🗑️envelope-genesis-and-displaced-snapshot-retirements/🦀️.rs:345` |
| 131 | guest | `ArtifactStoreMutationDagRetirement` | no | mutation DAG retirement reached Drop before every exact nested owner was terminal-empty | `🏪️store/🔗️read/🧮️cursor-ledger-and-vcs-retirements/🦀️.rs:110` |
| 132 | guest | `ArtifactStoreVcsRetirement` | no | VCS retirement reached Drop before every exact history backing and factory became terminal-empty | `🏪️store/🔗️read/🧮️cursor-ledger-and-vcs-retirements/🦀️.rs:372` |
| 133 | guest | `MemberStoreOwnedBatch` | no | erased member batch dropped before terminal owner release | `🏪️store/🧩️composition/📨️emission/📦️owned/🦀️.rs:178` |
| 134 | guest | `StagedRootRetirement` | no | staged root retirement dropped before all exact outgoing owners were closed | `🏪️store/🧩️composition/🗄️durable-group/📜️wire/📥️lifted/🗄️durable-group/🏗️staged-root-retirement-and-commit-phases/🦀️.rs:154` |
| 135 | guest | `DurableOwnedMapCommitHostV1` | no | retained Map host reached Drop before exact terminal owner handoff | `🏪️store/🧩️composition/🗄️durable-group/🚢️commit/🏠️commit-host/🦀️.rs:105` |
| 136 | guest | `-` | no | durable owned group coordinator reached Drop before exact terminal emptiness | `🏪️store/🧩️composition/🗄️durable-group/🚢️commit/🚢️map-assembly-commit-and-publication-steps/🦀️.rs:867` |
| 137 | guest | `DurableOwnedMapCommitOperationV1` | no | retained Map commit operation reached Drop before exact terminal owner handoff | `🏪️store/🧩️composition/🗄️durable-group/🚢️commit/🚢️map-assembly-commit-and-publication-steps/🦀️.rs:938` |
| 138 | guest | `-` | no | durable owned group coordinator reached Drop before exact terminal emptiness | `🏪️store/🧩️composition/🗄️durable-group/🚢️map-assembly-commit-and-publication-steps/🦀️.rs:867` |
| 139 | guest | `DurableOwnedMapCommitOperationV1` | no | retained Map commit operation reached Drop before exact terminal owner handoff | `🏪️store/🧩️composition/🗄️durable-group/🚢️map-assembly-commit-and-publication-steps/🦀️.rs:938` |
| 140 | guest | `DurableOwnedMapRecoveryOperationV1` | no | retained committed Map recovery reached Drop before exact terminal owner handoff | `🏪️store/🧩️composition/🗄️durable-group/🛠️map-assembly-recovery-completion/🦀️.rs:67` |
| 141 | guest | `DurableOwnedMapRecoveryHostV1` | no | committed Map recovery host reached Drop before terminal owner handoff | `🏪️store/🧩️composition/🗄️durable-group/🛠️map-assembly-recovery-completion/🦀️.rs:131` |
| 142 | guest | `DurableOwnedMapRecoveryAdmissionV1` | no | committed recovery admission reached Drop before exact DB witness transfer | `🏪️store/🧩️composition/🗄️durable-group/🛣️map-commit-recovery-hosts-and-assembly-owners/🦀️.rs:140` |
| 143 | guest | `-` | no | durable fixed-three Map assembly reached Drop before mounted or terminal owner handoff | `🏪️store/🧩️composition/🗄️durable-group/🧱️map-assembly-open-and-recovery-steps/🦀️.rs:764` |
| 144 | guest | `MemberStoreOpenRetained` | no | member-open reached Drop before exact adoption or bounded rejection retirement | `🏪️store/🧩️composition/🚪️open/🏭️operation/📥️lifted/🚪️open/🦀️.rs:215` |
| 145 | guest | `InitialMemberStoreOpen` | no | member-open operation dropped before exact member handoff or bounded close | `🏪️store/🧩️composition/🚪️open/🏭️operation/🦀️.rs:890` |
| 146 | guest | `MemberOpenRequest` | no | member-open input reached Drop before adoption or bounded retirement | `🏪️store/🧩️composition/🚪️open/🦀️.rs:483` |
| 147 | guest | `OriginalPublicationAssembly` | no | original semantic assembly dropped before all custody transferred or retired | `🏪️store/🧬️snapshot-clone/📦️assembly/🦀️.rs:142` |
| 148 | guest | `RetainedCloneCursorHandoff` | no | retained clone cursor handoff reached Drop before terminal-empty ownership | `🏪️store/🧬️snapshot-clone/🚚️handoff/🦀️.rs:68` |
| 149 | guest | `ArtifactCursor` | no | artifact cursor reached Drop before its exact staged root was adopted or returned for retirement | `🏪️store/🧭️cursor/🦀️.rs:172` |
| 150 | guest | `ArtifactCanonicalValueAdmission` | no | canonical value admission dropped before returning its source | `🏪️store/🧵️canonical-edit/🌱️value/🪪️admission/🦀️.rs:341` |
| 151 | guest | `ArtifactCanonicalJsonReader` | no | canonical reader dropped before exact root transfer or retirement | `🏪️store/🧵️canonical-edit/📖️reader/🦀️.rs:190` |
| 152 | guest | `RetainedPersistedDocumentHydration` | no | persisted document hydration reached Drop before exact handoff or bounded retirement | `🏪️store/🧾️document/📜️history/💧️hydration/🧹️hydration-retirement-drop-and-completion/🦀️.rs:223` |
| 153 | guest | `RetainedTypedPackSession` | no | retained typed pack session reached Drop before exact terminal-empty close | `🏪️store/🧾️document/📥️mounted-pack/🦀️.rs:468` |
| 154 | guest | `ArtifactChildRetirement` | no | child retirement cursor dropped before terminal-empty | `🏪️store/🪆️child/🧵️owner/♻️retirement/🪆️child/🦀️.rs:43` |
| 155 | guest | `TransientStoreRetirement` | no | transient store retirement reached Drop before terminal-empty ownership | `🏪️store/🫧️ephemeral/🌫️transient-and-interaction-stores/🦀️.rs:498` |
| 156 | guest | `ArtifactEphemeralTaskPreparation` | no | ephemeral preparation dropped before terminal-empty ownership | `🏪️store/🫧️ephemeral/📢️publication/🧩️preparation/🦀️.rs:247` |
| 157 | guest | `RetainedHistoryDecode` | no | retained history decoder reached Drop before every native receiving owner was closed | `📡️spr/📜️history/🦀️.rs:617` |
| 158 | host or page side | `NativeActorSource` | no | actor Source dropped before funded closure | `📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🏊️kernel-pool/🎟️actor-source/🦀️.rs:45` |
| 159 | host or page side | `-` | no | ns published since the last take. `resync` says frames were dropped before these, /// because nobody took them | `📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/📦️kernel-runtime/🏊️kernel-pool/🛰️background-settle/🦀️.rs:13` |
| 160 | host or page side | `EngineCanvasPacket` | no | original EngineCanvas scene dropped before paid retirement | `📺️renderer/🧑‍🎨engine/🧱️elements/⚙️EngineCanvas/🎯️targets/🧊️wgpu/📦️prepared-engine-canvas/🦀️.rs:56` |
| 161 | guest | `ArtifactStoreInitializationJob` | no | artifact store initialization job reached Drop before exact candidate handoff or terminal retained close | `🔌️plugin/♻️lifecycle/🦀️.rs:659` |
| 162 | guest | `OriginalTurnOutput` | no | resident turn output reached Drop before original acknowledgement | `🔌️plugin/⚛️reactor/🎟️context/🌉️call/📤️turn-output/🦀️.rs:97` |
| 163 | guest | `OriginalActorGuestEntry` | no | original guest entry reached Drop before its paid fault and context closure | `🔌️plugin/⚛️reactor/🎟️context/🌉️call/🦀️.rs:222` |
| 164 | guest | `PageSlot` | no | original Reactor publication reached Drop before receiving and refused output closed | `🔌️plugin/⚛️reactor/🏃️runtime/📮️publication/🦀️.rs:106` |
| 165 | guest | `OriginalInferenceJob` | no | original inference job dropped before full source closure | `🔌️plugin/⚛️reactor/💼️jobs/💡️infer/🦀️.rs:310` |
| 166 | guest | `ControlEventHome` | no | control event reached Drop before paid retirement | `🔌️plugin/⚛️reactor/🔄️turn/🔌️extension-invocation-and-command-ingress/🛑️control-event/🦀️.rs:22` |
| 167 | guest | `ControlFrameHome` | no | control frame home reached Drop before paid retirement | `🔌️plugin/⚛️reactor/🔄️turn/🔌️extension-invocation-and-command-ingress/🛑️control-response/🦀️.rs:42` |
| 168 | guest | `RefusedPublicationOwner` | no | original refused publication reached Drop before explicit funded retirement | `🔌️plugin/⚛️reactor/🔄️turn/🩹️reconcile-drive-and-publication-receipts/🦀️.rs:149` |
| 169 | guest | `ReactorTaskSlot` | no | reactor task slot reached Drop before its bounded terminal disposal | `🔌️plugin/⚛️reactor/🧵️executor/🦀️.rs:81` |
| 170 | guest | `ArtifactOriginalCommandWire` | no | native command wire reached Drop before its original owners closed | `🔌️plugin/🎮️command/🎟️typed/📨️wire/🦀️.rs:52` |
| 171 | guest | `OriginalTypedCommandSource` | no | typed command source reached Drop before original custody returned | `🔌️plugin/🎮️command/🎟️typed/🦀️.rs:157` |
| 172 | guest | `ArtifactFixedRegistry` | no | fixed artifact owner registry reached Drop before every exact owner was transferred to bounded retirement | `🔌️plugin/🏛️ownership/🦀️.rs:538` |
| 173 | guest | `ConfigurationWorker` | no | configuration source or session dropped before original paid close | `🔌️plugin/👷️job/🏛️reserved/⚙️worker/🦀️.rs:45` |
| 174 | guest | `RefusedWorkerSource` | no | original refused worker source dropped before paid physical retirement | `🔌️plugin/👷️job/🚪️session/🦀️.rs:66` |
| 175 | guest | `ControlFrameReceiver` | no | control frame reached Drop before paid transfer or close | `🔌️plugin/👷️job/🧾️commit-witness/🛑️abandon/📦️frame/🦀️.rs:51` |
| 176 | guest | `ControlResponseSlot` | no | control response reached Drop before paid retirement | `🔌️plugin/👷️job/🧾️commit-witness/🛑️abandon/📮️response/🦀️.rs:20` |
| 177 | guest | `-` | no | odec+format-descriptor under ONE shared assembly /// guard (dropped before the next step), then one `io_regist | `🔌️plugin/📜️declaration/🌳️tree/🦀️.rs:358` |
| 178 | guest | `CompletionRetirement` | no | original completion reached Drop before its exact cell and payload returned | `🔌️plugin/📜️declaration/🧩️app/🛬️lifted/♻️retirement/🦀️.rs:91` |
| 179 | guest | `Cursor` | no | vacant opaque backing reached Drop before actual release | `🔌️plugin/📬️completion/♻️vacant/🦀️.rs:25` |
| 180 | guest | `InteractionRetirement` | no | interaction retirement dropped before exact byte and allocation emptiness | `🔌️plugin/🕹️interaction/♻️retirement/🦀️.rs:236` |
| 181 | guest | `CapturedRootRetirement` | no | local interaction capture dropped before its exact Store read return was reclaimed | `🔌️plugin/🕹️interaction/📖️capture/🦀️.rs:182` |
| 182 | guest | `LocalInteractionLiveQuery` | no | live local interaction query dropped before all exact captured roots returned | `🔌️plugin/🕹️interaction/📡️live/🦀️.rs:292` |
| 183 | guest | `LocalInteractionInputReads` | no | local interaction input reads dropped before both exact Store returns completed | `🔌️plugin/🕹️interaction/🔐️authority/📖️inputs/🦀️.rs:75` |
| 184 | host or page side | `OriginalActivationOpening` | no | original activation reached Drop before reservation and startup returned | `🔌️plugin/🖥️host/🎠️activation/🧭️original.rs:41` |
| 185 | host or page side | `GuestRelayOriginalRoot` | no | original Host root dropped before funded source and guest receipt closure | `🔌️plugin/🖥️host/🔔️wake/🎟️root/🦀️.rs:73` |
| 186 | host or page side | `GuestRelayWakeContextTurn` | no | original Host context loan reached Drop before cumulative receipt acknowledgement | `🔌️plugin/🖥️host/🔔️wake/🦀️.rs:27` |
| 187 | host or page side | `OriginalShardEvent` | no | original Event reached Drop before source and pending result returned | `🔌️plugin/🖥️host/🧵️shard/🎟️grant/📨️event/🦀️.rs:48` |
| 188 | guest | `CompositionPinsRetirement` | no | composition-pin retirement reached Drop before every displaced identity owner was bounded-closed | `🔌️plugin/🗃️document/🏷️candidate-publication-and-composition-pins/🦀️.rs:97` |
| 189 | guest | `ArchiveBlobRequest` | no | archive blob request reached Drop before original retirement | `🔌️plugin/🗃️document/📄️blob-request.rs:58` |
| 190 | guest | `ActiveArtifactEnvelopeDecode` | no | active envelope decode reached Drop before its worker and rejected owner were terminal empty | `🔌️plugin/🗃️document/📨️envelope-decode-and-ingress/🦀️.rs:325` |
| 191 | guest | `ActiveArtifactEnvelopeIngress` | no | artifact envelope ingress reached Drop before every admitted page was transferred or bounded-closed | `🔌️plugin/🗃️document/📨️envelope-decode-and-ingress/🦀️.rs:380` |
| 192 | guest | `ArchivePlanRequest` | no | archive plan request reached Drop before original retirement | `🔌️plugin/🗃️document/📮️archive-plan-request.rs:63` |
| 193 | guest | `PendingDocumentArchiveMember` | no | recursive document archive member reached Drop before its source and page owners were terminal empty | `🔌️plugin/🗃️document/🗄️document-archive-load/🦀️.rs:209` |
| 194 | guest | `ActiveDocumentArchiveLoad` | no | recursive document archive operation reached Drop before its retained input owner was terminal empty | `🔌️plugin/🗃️document/🗄️document-archive-load/🦀️.rs:636` |
| 195 | guest | `ArchivePlanEmitter` | no | archive plan emitter reached Drop before original retirement | `🔌️plugin/🗃️document/🗺️archive-plan-emitter.rs:74` |
| 196 | guest | `ActiveArtifactStoreReplacement` | no | artifact store replacement reached Drop before initializer/candidate/displaced-store ownership was terminal em | `🔌️plugin/🗃️document/🧰️store-replacement-initializer-and-retirement/🦀️.rs:419` |
| 197 | guest | `JsonBackingOwner` | no | host JSON original frame reached Drop before admitted release | `🔌️plugin/🧠️interpreter/🏃️runtime/🎛️operation/📥️input/🦀️.rs:32` |
| 198 | guest | `OwnedActorStartup` | no | Owned startup reached Drop before original storage/source closure or paid final transfer | `🔌️plugin/🧠️interpreter/🏃️runtime/🏗️startup/🦀️.rs:97` |
| 199 | guest | `OwnedGuestInstance` | no | Owned original instance reached Drop before its paid Core and source close | `🔌️plugin/🧠️interpreter/🏃️runtime/🛰️owned-operation-and-guest-instance/🦀️.rs:123` |
| 200 | guest | `CoreInstanceOpening` | no | original Core resources reached Drop before paid retirement or custody transfer | `🔌️plugin/🧠️interpreter/🏗️instance/🦀️.rs:151` |
| 201 | guest | `CheckpointOutputRetirement` | no | checkpoint original output reached Drop before admitted release | `🔌️plugin/🧠️interpreter/📸️checkpoint-codec/🦀️.rs:108` |
| 202 | guest | `OriginalHostState` | no | original host state reached Drop before paid import/stream/diagnostic retirement | `🔌️plugin/🧠️interpreter/🚪️io/📞️imports/🦀️.rs:32` |
| 203 | guest | `PrivateChildInputPages` | no | private genesis input dropped before exact pages and whole backing returned | `🔌️plugin/🧩️composition/📨️emission/🌱️genesis/📄️input/🦀️.rs:166` |
| 204 | guest | `-` | no | `semio_framework_schema_registry::assembly::begin()` guard (dropped before returning); /// io entries get a ha | `🔌️plugin/🧩️extension/🛬️lifted/🌳️tree/🦀️.rs:21` |
| 205 | guest | `ActionIngressRecord` | no | original action ingress reached Drop before paid terminal retirement | `🔌️plugin/🧵️instance/🏪️stores/📥️staging/📮️action-ingress/🦀️.rs:74` |
| 206 | guest | `ArtifactCommandCheckpointCursor` | no | checkpoint capture reached Drop before its original metadata removal | `🔌️plugin/🧵️retained-command/📸️checkpoint/👣️cursor/🦀️.rs:37` |
| 207 | guest | `-` | no |  /// 🧊️ The executor-owned custody of a spawned task's run: dropped before its first poll, the run retires col | `🔌️plugin/🧵️task/🛬️source/🦀️.rs:77` |
| 208 | guest | `SnapshotReadReturnPump` | no | returned snapshot-read pump reached Drop before its exact disposer was terminal-empty | `🔌️plugin/🪆️child/♻️child-retirement-and-return-pump/🦀️.rs:188` |
| 209 | guest | `ChildMemberRetirement` | no | child-member retirement reached Drop before its exact owner was terminal-empty | `🔌️plugin/🪆️child/♻️child-retirement-and-return-pump/🦀️.rs:267` |
| 210 | guest | `OwnedDocumentMemberIngress` | no | owned document member ingress reached Drop before exact handoff or bounded close | `🔌️plugin/🪆️child/📥️document-member-ingress/🦀️.rs:125` |
| 211 | guest | `OwnedDocumentMemberIngressRegistry` | no | owned document member ingress registry reached Drop before every request owner was handed off or bounded-close | `🔌️plugin/🪆️child/📥️document-member-ingress/🦀️.rs:263` |
| 212 | guest | `ChildMemberRegistry` | no | fixed child-member registry reached Drop before every exact member was transferred to bounded retirement | `🔌️plugin/🪆️child/🗂️member-registry/🦀️.rs:412` |
| 213 | guest | `WindowConfigPackLoad` | no | window config Pack load reached Drop before terminal-empty handoff or retirement | `🔌️plugin/🪟️window/🎚️config/📥️retained/🧩️pack-load-contract-and-value-frames/🦀️.rs:104` |
| 214 | guest | `ComputeOriginalCaller` | no | compute original caller reached Drop before its paid roots closed | `🛎️services/🧮️compute/🎟️original-caller/🦀️.rs:165` |
| 215 | host or page side | `HistoryView` | no | history result reached Drop before page/range/admission retirement | `🛢️db/⚙️engine/🎫️handle/🎟️history-view-lease-and-journal-sink/🦀️.rs:61` |
| 216 | host or page side | `HistoryReplayFuture` | no | history replay reached Drop before retained source/result/page retirement | `🛢️db/🗿️artifact/📜️history/⏳️replay-future/🦀️.rs:569` |
| 217 | host or page side | `HistoryReplayReservationCloseCursor` | no | history replay reservation reached Drop before retained retirement or exact resume | `🛢️db/🗿️artifact/📜️history/🛠️reservation-construction/🦀️.rs:321` |
| 218 | host or page side | `-` | no | committed WAL recovery reached Drop before exact three-Store terminal handoff | `🛢️db/🗿️artifact/🧬️contract/🛡️durable-group-recovery/🦀️.rs:136` |
| 219 | host or page side | `-` | no | etirement hook: every slot of that pool whose authority was dropped before its runner /// went terminal advanc | `🛢️db/🗿️artifact/🧹️runner-retirement-and-poll/🦀️.rs:170` |
| 220 | guest | `RetainedDictionaryInput` | no | typed input owner dropped before terminal-empty | `🧠️neural/⚙️engine/🧵️retirement/🦀️.rs:498` |

## 🧹️ Patches 50 and 51 (release guests report instead of stopping)

Helper: `semio_framework_trace::assert_cleanup` (`🧰️framework/🔨️modules/⏱️trace/🧹️cleanup-invariants`). Debug builds panic as before; release builds write one `[WARN] cleanup left behind …` line per asserting site (console warning) and go on. The text search above was incomplete: about 1,400 more `Drop` impls assert the same way with other wording.

- Rows 3, 96, 159, 177, 204, 219: not asserts (doc comments).
- Rows 45, 46, 51, 154, 158, 189, 192, 195 and the two typing owners under `⌨️typing/🎟️original`: the file is compiled by no crate, left as it is.
- Row 168: patch 36.

### Listed places kept hard

| row | runs in | why |
| - | - | - |
| 124 (the reservation half; the rest reports) | guest | the store's history reservation would stay taken and block every later commit |
| 135, 136, 137, 140, 141, 142, 143 | linked into the guest (durable group store; no CAD user action reaches it as far as read) | a durable group commit or recovery would stay undecided |
| 138, 139 | compiled by no crate | same code, second copy |
| 184 | host | an actor activation reservation would stay taken |
| 217 | host (database) | a history replay reservation would stay taken |
| 218 | host (database) | a committed durable group recovery would be lost |

### Kept hard beyond the list (83, patch 51)

The page restarts the editor from the saved document after such a stop. All are linked into the CAD guest; whether a user action reaches one is not established.

| owner | why | file |
| - | - | - |
| `AllocationTransactionRetirement` | a transaction would stay open | `🌱️value/⚠️refusal/♻️retirement:24` |
| `ArtifactEphemeralOneItemPublication` | a publication would stay unsettled | `🏪️store/🫧️ephemeral/📤️ephemeral-one-item-publication:296` |
| `ArtifactHistoryDirectoryCursor` | an authority or an issued action would be lost | `🔨️modules/🌿️vcs/🗃️history-ledger:65` |
| `ArtifactOwnedSprMutationTarget` | a reservation would stay taken | `📥️lifted/🧬️owned-schema/🧰️owned-spr-mutation-target-and-array-authority:60` |
| `ArtifactSnapshotCloseLease` | a lease would stay out | `🔌️plugin/🎞️media/📥️snapshot:25` |
| `ArtifactStoreHistoryLedgerRetirement` | a group visibility or commit would stay undecided | `🏪️store/🔗️read/🧮️cursor-ledger-and-vcs-retirements:226` |
| `BoxSessionPublication` | a publication would stay unsettled | `🧠️semio/🌊️session/🏗️box-publication:171` |
| `DeclaredToolCatalogAlias` | a lease would stay out | `🔌️plugin/👷️job/🏛️registration:69` |
| `DurableOwnedThreeStoreCommitV1` | a durable group commit would stay undecided | `🗄️durable-group/🚢️commit/🚢️map-assembly-commit-and-publication-steps:847` |
| `ErasedReadLease` | a lease would stay out | `🌱️value/🔗️read/🪪️lease:88` |
| `GroupOwnsPreparation` | in doubt whether it protects data | `🧩️composition/🌳️graph/🤝️group:127` |
| `HistoryFoldJob` | a lease would stay out | `🔗️causal/🔀️transition/🔁️fold:473` |
| `IndexedCollectionCommit` | a commit or checkpoint would stay half written | `📋️list/🔺️edit/🚚️commit:207` |
| `InlineChildRowSlot` | in doubt whether it protects data | `🪟️surface/🧬️artifact-codec-table-and-replay/📋️child-row.rs:299` |
| `InvalidJournalReceiptRetirementV1` | in doubt whether it protects data | `🗄️durable-group/🚢️commit/🧷️coordinator-types:22` |
| `JobProgressCheckout` | in doubt whether it protects data | `💼️job/📨️publication/🗃️progress-overlay-store:451` |
| `LawHygiene` | an authority or an issued action would be lost | `⏱️context/📒️ledger/🩺️silent-gate:40` |
| `LeaseRetirement` | a lease would stay out | `🪪️lease/📦️packages/🦀️rust:38` |
| `MountedMemberReadSlot` | a read would stay registered | `📥️staging/🧬️composer-api/📖️root-read.rs:19` |
| `MutationApplyEdit` | in doubt whether it protects data | `🏪️store/📬️paged-one-item/🧬️mutation-apply:605` |
| `NativeAllocationAuthority` | an authority or an issued action would be lost | `🎟️control/🧬️contract/🛂️allocation:39` |
| `NativeAllocationTransaction` | a transaction would stay open | `🎟️control/🧬️contract/🛂️allocation:59` |
| `NativeDecodeAdmissionProgress` | in doubt whether it protects data | `🌱️value/🛬️decode/🛂️allocation:165` |
| `NativeDecodeAllocationProgress` | in doubt whether it protects data | `📬️outcome/🛂️allocation/📊️progress:27` |
| `NativeEncodeAdmissionProgress` | in doubt whether it protects data | `🌱️value/🛫️encode/🛂️allocation:139` |
| `NativeEncodeAllocationProgress` | in doubt whether it protects data | `📬️outcome/🛫️encoding/🛂️allocation:43` |
| `NativeEncodingParentAssociation` | a lease would stay out | `🔨️modules/🌱️value/🫴️receiving:211` |
| `NativeReceivingEffect` | in doubt whether it protects data | `🏭️construction/📦️effect/🧳️frame:783` |
| `NeuralCacheInsert` | in doubt whether it protects data | `🧠️neural/⚙️engine/🌱️cache:47` |
| `OriginalCheckpointCheckout` | in doubt whether it protects data | `🕰️history/🏁️replay/checkout.rs:53` |
| `OriginalCheckpointPublication` | a publication would stay unsettled | `🕰️history/🏁️replay/checkpoint.rs:58` |
| `OriginalChildEditorCommandAuthority` | a publication would stay unsettled | `🪆️child/🎯️editor/📨️command:87` |
| `OriginalClockAuthority` | an authority or an issued action would be lost | `🧵️job/🕰️clock-identity-and-budget/⏱️recorded:103` |
| `OriginalCommitMetadata` | a commit or checkpoint would stay half written | `⚙️engine/🌿️branch/commit.rs:42` |
| `OriginalDeclaredToolCatalog` | a lease would stay out | `🔌️plugin/👷️job/🏛️registration:39` |
| `OriginalDownloadCustody` | in doubt whether it protects data | `📜️declaration/🎞️media/📤️original-download-custody:537` |
| `OriginalEffectAuthority` | an authority or an issued action would be lost | `🎟️control/📨️reply/🏭️producer-engine:142` |
| `OriginalFailureStorage` | state taken from its owner would not be put back | `♻️retirement/🧬️contract/♻️failure:59` |
| `OriginalHistoryBranchMetadata` | in doubt whether it protects data | `🏪️store/⚙️engine/🌿️branch:83` |
| `OriginalHistorySource` | in doubt whether it protects data | `🎮️operation/🧬️native/🔗️history:101` |
| `OriginalHistoryTransitionBatch` | in doubt whether it protects data | `⚙️engine/🌿️branch/📜️transitions:86` |
| `OriginalMutationDagSeeds` | a commit or checkpoint would stay half written | `📡️replication/🔗️causal/🌱️original-seeds:44` |
| `OriginalRepinPublication` | a publication would stay unsettled | `🕰️history/🏁️replay/repin.rs:76` |
| `OriginalReplayPublication` | a publication would stay unsettled | `🏪️store/🕰️history/🏁️replay:238` |
| `OriginalReplayStage` | in doubt whether it protects data | `🕰️history/🏁️replay/📬️publication:95` |
| `OriginalSlotRetirement` | in doubt whether it protects data | `🧬️retained-clone/📦️original-slot/♻️retirement:108` |
| `OriginalStreamAbort` | a publication would stay unsettled | `🕰️history/🏁️replay/abort.rs:66` |
| `OriginalSurfaceRefresh` | in doubt whether it protects data | `⚛️reactor/🪟️surfaces/native.rs:92` |
| `OriginalSurfaceViewCapture` | state taken from its owner would not be put back | `⚛️reactor/🪟️surfaces/read.rs:186` |
| `OriginalSurfaceViewRead` | a read would stay registered | `⚛️reactor/🪟️surfaces/read.rs:128` |
| `OriginalToolRunJobPortRetirement` | a lease would stay out | `🔌️plugin/📜️declaration/⏯️tool-run:212` |
| `OriginalTypingCommit` | a commit or checkpoint would stay half written | `🔌️plugin/🧵️instance/⌨️original-typing:62` |
| `OriginalTypingDispatch` | in doubt whether it protects data | `🔌️plugin/🧵️instance/⌨️original-typing:147` |
| `OriginalWindowTransientCapture` | a read would stay registered | `🪟️window/🫧️transient/🎟️capture:34` |
| `OriginalWorkActionIssuer` | a commit or checkpoint would stay half written | `🎟️control/🧬️contract/🎟️work-action:108` |
| `OriginalWorkActionReservation` | a reservation would stay taken | `🎟️control/🧬️contract/🎟️work-action:39` |
| `OriginalWorkPerformedReceipt` | issued work would stay unsettled | `🧬️contract/🎟️work-action/⚙️operation:63` |
| `OriginalWorkScope` | a commit or checkpoint would stay half written | `🎟️control/🧬️contract/🎟️work-action:24` |
| `OwnedChildQueryFrame` | in doubt whether it protects data | `🧵️instance/🪆️children/📍️query-frame:72` |
| `OwnedMemberRead` | a read would stay registered | `📥️staging/🧬️composer-api/📖️root-read.rs:142` |
| `OwnedMemberReadBirth` | a read would stay registered | `📥️staging/🧬️composer-api/📖️root-read.rs:91` |
| `PeerRosterPublication` | a publication would stay unsettled | `🔨️modules/🔌️plugin/👥️peer:927` |
| `PerformedClaim` | a claim would stay taken | `🛫️encoding/🎟️effect/🏭️producer:6` |
| `PreparedChildContentEntry` | in doubt whether it protects data | `🔌️plugin/📜️declaration/🪆️child:253` |
| `PreparedHistoryReadRetirement` | a read would stay registered | `🕰️history/📐️planning/🎟️admission:65` |
| `PresencePeersCommit` | a commit or checkpoint would stay half written | `🏪️store/👥️presence/👥️presence-store-and-peers-publication:73` |
| `PresencePeersPublication` | a publication would stay unsettled | `🏪️store/👥️presence/👥️presence-store-and-peers-publication:141` |
| `ReadLease` | a lease would stay out | `🔨️modules/🌱️value/🔗️read:158` |
| `ReadLeaseIssue` | a lease would stay out | `🌱️value/🔗️read/🪪️issue:51` |
| `ReadOwnershipRegistry` | a read would stay registered | `🔨️modules/🌱️value/🔗️read:68` |
| `RegistryLeaseRetirement` | a lease would stay out | `🧠️neural/⚙️engine/📔️registry:183` |
| `RetainedOriginalSlot` | a read would stay registered | `🌱️value/🧬️retained-clone/📦️original-slot:183` |
| `RetainedPublicationRoot` | a publication would stay unsettled | `🌱️value/📣️publication/🌳️root:59` |
| `SessionConstructionCursor` | in doubt whether it protects data | `🧠️semio/🌊️session/🏗️construction:105` |
| `SessionState` | an authority or an issued action would be lost | `🧠️semio/🌊️session/🧠️session-core:292` |
| `TimeTravelStoreState` | in doubt whether it protects data | `🔌️plugin/⏪️time-travel/🗄️store-state:163` |
| `ToolCancellationIssuer` | in doubt whether it protects data | `🔌️plugin/♻️cancellation/🎟️issuer:302` |
| `ToolCancellationLease` | a lease would stay out | `🔨️modules/🔌️plugin/♻️cancellation:290` |
| `ToolCancellationLeaseRetirement` | a lease would stay out | `🔌️plugin/♻️cancellation/📦️lease:150` |
| `ToolRunPublicationIngress` | a publication would stay unsettled | `🔌️plugin/⏯️tool-run/🎟️publication:68` |
| `TypedWindowConfigPublication` | a publication would stay unsettled | `🎚️config/📜️contract/🔏️pack-authority-and-publication:98` |
| `UiResidentPermit` | a permit would be returned twice or never | `🖱️ui/🧬️contract/🎟️resident:317` |
| `VcsArtifactApp` | a lease would stay out | `🔨️modules/🔌️plugin/🧵️instance:90` |

Not touched either: `debug_assert!` drops (already silent in release), drops that retire themselves, and `LocalInteraction`-style code that leaks and returns.

### Follow-up: plugins outside the CAD guest (446 `Drop` impls, not touched)

| plugin | count |
| - | - |
| 🗄️stdio | 163 |
| 📏️layout | 66 |
| 🖨️raster | 41 |
| 🌀️procedural | 40 |
| 🧩️puzzle | 33 |
| 🖍️draw | 27 |
| 🌊️flow | 21 |
| 🔋️energy | 13 |
| 🏗️fem | 10 |
| 📕️norm | 9 |
| 📸️remodel | 7 |
| 🔱️trinity | 4 |
| ✒️writer | 4 |
| 🏭️process | 3 |
| 🀄️wfc | 2 |
| 🎞️animate | 1 |
| 🌍️gis | 1 |
| ➗️mathematical | 1 |

### Which of the 83 reading alone can decide

Sorted by reading the `Drop` bodies only; nothing was built.

#### A. Decided from the `Drop` body: can report (next patch) (4)

- `NeuralCacheInsert`: a cache entry is lost, nothing else
- `VcsArtifactApp`: the app instance itself goes; its `Drop` cancels the scope first
- `PeerRosterPublication`: `debug_assert!`: already silent in release, no change needed
- `LawHygiene`: test-law scaffolding, not a product drop

#### B. Decided from the `Drop` body: stays hard (6)

- `JobProgressCheckout`: ABA and handback check of a checked-out slot
- `UiResidentPermit`: a permit returned twice
- `PerformedClaim`: an occupied claim slot means the work is claimed twice
- `ArtifactHistoryDirectoryCursor`: the drop marks the history directory abandoned, which refuses later ledger work
- `DurableOwnedThreeStoreCommitV1`: durable group decision
- `InvalidJournalReceiptRetirementV1`: journal receipt of a durable group

#### C. One more read decides it: is anything that outlives the owner still waiting for it? (29)

- `ArtifactSnapshotCloseLease`: snapshot lease
- `ErasedReadLease`: read lease
- `LeaseRetirement`: lease retirement
- `ReadLease`: read lease (returns before its drops while unwinding, so a release version must return too)
- `ReadLeaseIssue`: read issue (same)
- `ReadOwnershipRegistry`: the read registry itself
- `RegistryLeaseRetirement`: registry source lease
- `OriginalSlotRetirement`: slot retirement (same early return)
- `RetainedOriginalSlot`: do readers keep the slot alive? if not this is memory safety
- `RetainedPublicationRoot`: is the candidate already installed in the root?
- `GroupOwnsPreparation`: does a field abort the group visibility in its own `Drop`?
- `ArtifactStoreHistoryLedgerRetirement`: same question for the ledger retirement
- `PreparedChildContentEntry`: holds a shared visibility, not its owner
- `SessionConstructionCursor`: is a half-built session ever visible?
- `SessionState`: geometry session teardown: who waits for `closed`?
- `ArtifactEphemeralOneItemPublication`: presence publication: does the store wait for it?
- `PresencePeersPublication`: same for the peer roster
- `PresencePeersCommit`: same for the peer commit
- `DeclaredToolCatalogAlias`: tool catalog lease
- `ToolCancellationLeaseRetirement`: cancellation lease retirement
- `ToolCancellationLease`: cancellation lease
- `ToolCancellationIssuer`: cancellation issuer claim
- `OriginalToolRunJobPortRetirement`: tool port lease and queue
- `OriginalWindowTransientCapture`: window read authority
- `InlineChildRowSlot`: child row slot of a member read
- `MountedMemberReadSlot`: member read control
- `OwnedChildQueryFrame`: member query frame
- `OwnedMemberRead`: member read
- `OwnedMemberReadBirth`: member read birth

#### D. Decidable by reading the path that opens what the owner closes (14)

- `OriginalSurfaceRefresh`: surface source taken from the app: is it put back?
- `OriginalSurfaceViewCapture`: same, view cache
- `OriginalSurfaceViewRead`: same, view read
- `OriginalTypingCommit`: typing transaction: who else commits or aborts it?
- `OriginalTypingDispatch`: same
- `ToolRunPublicationIngress`: ToolRun publication transaction
- `TypedWindowConfigPublication`: window configuration publication
- `OriginalChildEditorCommandAuthority`: child publication authority
- `OriginalDownloadCustody`: download claim in the source stock
- `PreparedHistoryReadRetirement`: history issuers installed in the store
- `MutationApplyEdit`: edit half applied: it already drops its authority; is the decision then lost?
- `TimeTravelStoreState`: time-travel finalization request
- `OriginalClockAuthority`: clock producer
- `OriginalFailureStorage`: failure storage

#### E. Reading is not enough: needs a law that drops the owner and then runs the next command (30)

`AllocationTransactionRetirement`, `NativeAllocationAuthority`, `NativeAllocationTransaction`, `NativeDecodeAdmissionProgress`, `NativeDecodeAllocationProgress`, `NativeEncodeAdmissionProgress`, `NativeEncodeAllocationProgress`, `NativeEncodingParentAssociation`, `NativeReceivingEffect`, `OriginalEffectAuthority`, `OriginalWorkActionIssuer`, `OriginalWorkActionReservation`, `OriginalWorkPerformedReceipt`, `OriginalWorkScope`, `ArtifactOwnedSprMutationTarget`, `HistoryFoldJob`, `IndexedCollectionCommit`, `OriginalMutationDagSeeds`, `OriginalReplayStage`, `OriginalCheckpointCheckout`, `OriginalCheckpointPublication`, `OriginalCommitMetadata`, `OriginalDeclaredToolCatalog`, `OriginalHistoryBranchMetadata`, `OriginalHistorySource`, `OriginalHistoryTransitionBatch`, `OriginalRepinPublication`, `OriginalReplayPublication`, `OriginalStreamAbort`, `BoxSessionPublication`. These are allocation, encode and decode settlement, and commit, checkpoint and history custody.
