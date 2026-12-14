# IFC4 missing classification code, canonical 1525

The warm emitter checks the holder, then the authored system. If the code is absent from that system, it emits a six-attribute IFC4 IFCCLASSIFICATIONREFERENCE with unset location, the optional authored code, unset name, the issued system reference, unset description and unset sort. Empty code is unset. It caches the new reference by the authored (system, code) pair before collecting relations. A missing holder or system emits no fallback.

Private parse-checked drafts:
- `🗑️generated/ifc4-missing-code-catalog-receipt-1525.rs`, SHA-256 `7aea4b3cafce4b14ad59e9f4ba54cf08c062e47d831feb3c44cbae405979306d`.
- `🗑️generated/ifc4-missing-code-row-draft-1525.rs`, SHA-256 `9f9d4c69043be9206305625a88414207d6810b8744ae06e0186211916fd11796`.

The first is an appended same-module fragment with separate paid holder and missing-code catalog receipt admissions. The row draft is a private incremental row constructor only. Both are incomplete and must not be mounted as a finished feature. They have been rustfmt parsed, not compiled or funded-tested.

The source contract lends only the pending assignment. A reusable registry must compare a later pending system/code with prior authored keys via a new paid historical-coordinate accessor, or retain an explicitly paid owned key. Existing group ledger positions address only existing catalog entries, so a separate fallback key representation and group accessor are needed. A source-bound owner must validate the receipt and graph tail on every resumed mutation, issue and retain the generated-reference receipt, and ensure the first matching prior fallback is reused before appending. The row draft accepts raw inputs privately and therefore must only be invoked through that owner.

Required tests include empty and nonempty codes, duplicate pair across holders, same code in distinct systems, absent holder/system, changed source/graph/tail and cancellation, and one-item 64-work progress with long UTF-8 keys. No complete assignment/relationship feature can be claimed until those pass.

## Private 1546 append stage

`bim-paid-missing-classification-reference-funded-1546-delta` manifest SHA-256 `b93e7ce4c11710d78b2dc5cb6e5ad59d3e0e2d50c11cfa0161528546a3ba56f3`; source object `7c34bc2f83244d1a2e8cd69d0415612db5eafcf15c317904ca05640c53e914de`. Native overlay and Rust syntax verification succeeded in run `20261213T154737729Z-96299-3yu3y3`. This is not a compilation or execution.

The private writer admits a source-bound missing-code receipt and verifies the unchanged graph nonce and captured tail on every resumed build turn. It copies at most one UTF-8 character per paid turn, constructs the six warm fields and appends exactly one graph row. Receipt issuance rechecks its graph row, classification reference, issued position and source binding, then charges retained receipt admission. The code value is established by private incremental copying from the immutable pending source; the post-append recheck tests its shape and length, not an independent bytewise re-comparison. It has not been exercised under grants, nor does it provide deduplication, historical source-key access, group integration or source-exhaustion proof. Review and test those separately; do not infer whole-feature completion.

## Private 1551 dedup registry

The ordered private suffix is `bim-paid-missing-classification-reference-funded-1546-delta` (`b93e7ce4c11710d78b2dc5cb6e5ad59d3e0e2d50c11cfa0161528546a3ba56f3`), `bim-paid-missing-classification-registry-1551-delta` (`5c12d7c04f73f886f7802020f2470485e5c910f3ad65d97d68dcf66d8d9dada0`) and `bim-paid-missing-classification-registry-handoff-1551-delta` (`a9bccec8c878f1fd5cb6303d56335238aee64441df5a2384a30b01ba4676ca3e`). Final object `b01ad16d04fee9de7dea33d5c02f404afce12a6d44e73f376066813c9fc11a7b`. Native source verifier against canonical 1551 passed in `20261213T155422962Z-98217-cklztj`; no compilation or runtime test was performed.

The registry retains opaque issued fallback receipts. For each pending source assignment it scans them in insertion order, authenticates the same graph and classification source ID, and compares one code byte per turn with the issued immutable row. It reuses the first equal reference, or only after exhaustion privately admits the paid fallback writer. It retains and registers a new receipt before acknowledgement, and separates child retirement from acknowledgement. Existing actual source assignment replay charges one work unit; arbitrary borrower implementations must also leave enough of the 64-work grant for the child's fixed checks.

This owner alone does not establish a unique registry per graph: the future source-bound assembler must own exactly one registry throughout the full assignment traversal, control acknowledgement and retire its retained entries. Completion, historical-key group support, missing-holder/system omissions, and tests for duplicates and altered scope remain prerequisites. Native verification proves only overlay consistency and parsing, not Rust type checking or one-item progress.

## Private 1555 ledger ownership seam

`bim-paid-missing-classification-ledger-seam-1555-delta` (`9af4d5c7588bcafe2219fec36f73b669b948ce67442f8425d42bf81becaaec8f`) and `bim-paid-missing-classification-sort-gate-1555-delta` (`c5440f8c1c03ec8c2fbe94382266889881a807767d2e94e547f40cd1b31c3afe`) are ordered successors of canonical 1555. Final object `9bea5a34f222b45094fbfe1ad57e98ae8a2cd954442ae0c378018ab8b99ae00b`; native overlay and syntax run `20261213T155803239Z-99681-pxdnbv` passed. No type check or execution was run.

The existing source/graph-bound classification binding ledger retains one lazily admitted registry, forwards missing-code scans and acknowledgement, and separates active child retirement. Its close quote and step use the existing original IFC controlled-retirement pair helper; closure permanently denies further admissions. Sorting refuses while the registry or its retirement remains live. This establishes one registry per ledger, not uniqueness of the ledger per graph. The classification assignment traversal must call these private methods, capture fallback bindings, and provide fallback keys to the final group emitter; none of those steps is claimed here. The existing captured-count check still fails closed for unrecorded fallback assignments. Full cancellation, exact quote replay, duplicate-code and one-item 64-work behavior remain to be tested.

## Private 1601 fallback binding and group key

Ordered stages `bim-paid-missing-classification-binding-1601-delta` (`2788a7d490c93c3d79ce043670e2b06e2ebea654ed5b2de83f7bd86eb7ee5951`) and `bim-paid-missing-classification-group-key-1601-delta` (`57d5788fb22546b2a298c1b969b94eac2f459ea7aa570a36414f5a3417824219`) passed native overlay and syntax run `20261213T160438855Z-2325-6rlnvk` on canonical 1601. No type check or funded runtime test was run.

Fallback capture verifies the pending source coordinates, registry-retained result, graph-issued reference shape, source ordering and registry registration before adding a binding. The binding's optional catalog-entry index distinguishes generated references while retaining exact source assignment ordinals. The final association writer loans the fallback code from the original immutable ModelSnapshot by those ordinals; the system is the separately authenticated classification system. This avoids borrowing the mutable graph's text during row append. The existing per-reference sorted group check uses the system and optional catalog index, with equal fallback references established by the registry's bytewise comparison.

The main assignment traversal still must call the private fallback capture and acknowledge it exactly once; absent-system and absent-holder omission accounting remains separate. These stages do not by themselves establish source exhaustion, a unique ledger per graph, compilation, 64-work progress, or correct terminal publication. In particular test empty and multibyte missing codes, repeated identical pairs across holders, distinct systems with equal codes, denial and cancellation, and third-party IFC validation before claiming completion.

Independent IfcOpenShell synthetic IFC4 oracle `ifc4-missing-code-oracle.py` passed in run `20261213T160522976Z-2536-lqwee8`: it validates six-field reference creation, duplicate pair reuse, system separation, omitted missing system and empty-code unset. This is a schema and expected-group oracle, not a run of the staged Rust implementation.

## Private 1605 matched-holder traversal

`bim-paid-missing-classification-traversal-1605-delta` manifest `2615c5e544af4ff44615ba96c772b6649d462d745196a404da632b327eedc95b`, source objects `375de8b9c0e659e33397600eed8bce48f875cef0a60ff057138f5322d2adedc4` and `0ee011a93043f57188d2f74e007e9265464456ebb69703743fbe66e030620244`, passed native overlay/syntax verifier `20261213T160823761Z-3792-jmtsh8`. It has not been type-checked or run under a funded grant.

The matched-holder traversal separates prefunded phase changes from child work. For a missing code it admits the catalog proof, drives the ledger's retained dedup registry, captures the issued reference binding, retires the child in a retirement turn, and acknowledges the registry before yielding a captured outcome. The caller must acknowledge the original source only afterward. A proven existing holder with a missing system yields a distinct omission, tracked in strict source order and separately from captured bindings. Final group admission checks source exhaustion against captured bindings plus omissions, while terminal group counts still refer only to actual bindings.

The traversal requires an already authenticated matched holder and completed catalog lookup. It does not drive their production census, provide missing-holder omission proof, or prove that the caller uses its outcome to acknowledge source exactly once. Full source scheduling, cancellation, exact quote replay, duplicate and absent-holder cases remain to be tested before mounting as complete behavior.

## Private 1610 matched-holder assignment driver

`bim-paid-matched-classification-driver-1610-delta` manifest `1a5ffdb13fb19178fe3a617e4f8099e270359a74c528d59382baa2c03c909fa8`, object `ef67db8db4d4e69fd4e957cdf4c35509fa476ce475571623d5b09bf4c34374cd`, passed native source verifier `20261213T161200630Z-4859-r2k0ah` on canonical 1610. The verifier parses Rust and checks overlay identity; no type check or funded runtime test was performed.

The private owner admits a typed wall-type or contained-product holder receipt from the original pending assignment, opens the actual source-bound classification lookup, and dispatches found references to the ledger or absent-code/system results to the existing fallback traversal. It separately pre-funds phase changes and quotes the nested fallback writer retirement turn. A terminal outcome is returned only while the same source coordinates remain pending. A caller must retain this owner, use the quoted retirement turn, retire its fixed-size state, and acknowledge the original source only after the outcome.

This owner starts after holder matching. It does not prove a missing holder, enumerate all source assignments, authorize a second ledger, implement editor routing, or complete the surrounding graph. The holder census, source acknowledgement orchestration, bounded normal and retirement testing, compiler check, and cancellation tests remain outstanding.

## Private 1613 original-source acknowledgement schedule

Ordered stages `bim-paid-matched-classification-source-schedule-1613-delta` (`be90cb4b0de38c4c47aa349927cdaa49ed6a6983aa1e831bd2236257394fc98f`) and `bim-paid-matched-classification-source-fixture-1613-delta` (`ec5b84cd133a504e1b9651c8906fb008c6d5a526d25555673253888d0d8a0ebb`) passed native overlay and syntax run `20261213T161636648Z-6465-uo4hd3`. The fixture root postimage is `c99bf4d414bf0f37f7cf7bdc4ce1aa2eb3e2a194af80713018126baeca49c0f5`. No compiler or funded execution was run.

The schedule accepts an already matched typed holder, drives the authenticated classification assignment, retains its outcome, quotes and completes controlled child retirement, then advances the actual `OriginalClassificationAssignments` source at the retained coordinates before returning. It exposes opaque ledger and holder capabilities, not a raw IFC graph-ID constructor. The staged House fixture selects the actual `wt-ext-37` assignment, drives one-item/64-work turns and the quoted retirement turns, expects a captured outcome and rejects replay of its old source acknowledgement. It is a fixture assertion, not evidence that the Rust schedule has executed.

Complete holder enumeration, missing-holder omissions, full group publication, source/ledger global uniqueness, real-route integration and cancellation/denial execution remain outside this slice. Rebase the fixture splice over any newer shared exporter root before composing it.

## Private 1619–1625 scoped holder census

The contained-product census (`bim-paid-contained-classification-census-1619-delta`, `8b156f50b651773fb88c237039c042e022c01bad5e35bab8c18f1876cde31f89`) scans the completed same-graph containment receipts one byte at a time and retains the last matching contained product. Successors cover sweep keys (`f07544765842dbd18cc2276a669fca651e92f810b693748f4cc6f4ec5d63a8b7`), components (`2e5c484a09e3f80fdb373d7590a48946cd7e463030e1a33d201ae8efd88eeca3`), and annotation/grid keys (`b495181479cd9bc0d5333992e355ae94277e1159a262c73edd790de09dc7c975`). Exact canonical 1624 plus the latter two passed native source verifier `20261213T162522629Z-9550-kl0adt`. The sweep key follows the warm source's original ID for run zero and `:runN` for later runs, comparing bytes without allocating a key.

The Space census (`bim-paid-space-classification-census-1625-delta`, `fde099ababdc052f2d56647a5104d02a6297e5aed3b6b143a3fb1ff60a13886a`) borrows the completed source-bound Space inventory and same-graph containment frontier. It passed source verifier `20261213T162747305Z-10527-5io83g` against canonical 1625. Both census results prove only their own scope: neither licenses global absence nor overrides a later matching type.

Independent IfcOpenShell oracle `ifc4-contained-holder-oracle.py` verified both content-pinned historical captures contain 115 contained products in the 19 IFC classes mapped by these stages, and 12 non-contained spaces (run `20261213T162849360Z-10907-tg4c1b`). This checks historical class coverage, not execution of the staged Rust.

Warm holder lookup combines all linked elements and types and lets type keys override element keys. Complete correctness still requires typed project/site/building/storey, zone/area scheme, opening void and remaining type inventories, any supported option groups, authenticated whole-inventory exhaustion, collision precedence, and wiring the resulting receipt into the matched assignment scheduler. No compile, funded execution, or global absence proof was performed.

The subsequent spatial census stage `bim-paid-spatial-classification-census-1625-delta` (`dec6c6a138762a898f348a40853de310fd3da0948835069a3c2802092cf8787a`) follows the Space stage and passed native source verifier `20261213T163053600Z-11522-nem7n3`. It admits the same-graph deferred spatial chain, then scans the project key, one site, one building and all retained storey keys without copying. It explicitly refuses spatial extents outside the existing typed chain. Its completion remains spatial-scoped; it cannot establish a global holder or absence without the other inventories and collision precedence.

The independent historical oracle confirms both captures have project #466, site #475, building #479 and storeys #483, #487, #489 and #493 (run `20261213T163119525Z-11618-vfsyyi`). No type-check, funded execution, or global census was performed.

## Private 1634 Zone census

`bim-paid-zone-classification-census-1634-delta` manifest `1b9b7a979dba2ee6b46b9f8cabc9c9494eb1a4878891878ae924f24eb6f89715` passed native overlay and syntax run `20261213T163633231Z-13302-zy4jh8` against canonical 1634. Its two objects are `d12eb2eb2e2af2387164336929cc5dce7deeb6c4a1c8bf207470e98c6c51a1e5` and `9f865c8eefa6cfe3d4eb307e132e4e812a7078e344f80f7085b47b85aa9c763f`.

The scoped owner requires the full authored Zone count, every retained typed Zone occurrence, the completed Space inventory and the same-graph containment frontier. It authenticates each Zone ordinal through its existing frontier and compares one source key byte per turn. Its typed outcome only proves the Zone scope and must still participate in the whole-holder collision-precedence proof. The independent IfcOpenShell oracle confirms the two retained captures contain zones #3356 Day, #3361 Night and #3366 Service (`20261213T163646836Z-13365-9ythsk`). The stage was not type-checked or run under paid grants; AreaScheme, opening void, remaining type inventories, and global exhaustion remain unproven.

## Private 1637–1642 AreaScheme and type precedence

The Zone census was rebased onto the authored-Zone source as `bim-paid-zone-classification-census-1637-delta` (`6f5a86d021277c33b221cce92a5a9e5838742ccbe450955ae0525b80482ee184`), verified in `20261213T163759994Z-13808-p4nza5`.

The AreaScheme census `bim-paid-area-classification-census-1637-delta` (`f13958d89f87a21dd4092fb097db637b45221d1a5f42c2a1afee06ea27d800da`) follows it and passed `20261213T164013107Z-14476-n94w2y`. Since the existing House fixture retains only the last scheme owner, it borrows that typed contiguous frontier, incrementally recomputes each source key's GUID and verifies the exact IFCGROUP row before comparing holder bytes. The independent IfcOpenShell oracle confirms the two historical captures each contain the four AreaScheme groups #3371–3374 (`20261213T164036233Z-14568-jnh2lq`).

The partial type chain is `bim-paid-type-classification-census-1637-delta` (`56c9b511627b3ffd9159c5d22eb1f1f80238f1b240cbba58bd5f2f47bf1b14d5`), `bim-paid-frame-type-classification-census-1642-delta` (`09e4f1ed7bc1202068dbc2089520068026cea18d2218e2e2daec9abda3e7817b`) and `bim-paid-type-precedence-pair-1642-delta` (`a605c260d67ea048ec0e8a5a8f67c4f90cfd846a201508dd5b288ffa262a2cb2`). Native overlay and syntax run `20261213T164539235Z-16005-whnqmx` passed against canonical 1642. The pair selects the last matching type in warm lexical kind order across beam, ceiling, column, door, roof, slab, wall and window; beam/column support is limited to the currently retained first typed receipts and explicitly refuses larger inventories. IfcOpenShell verifies the exact corresponding House type tags and row IDs in both captures (`20261213T164254801Z-15198-eu7fjn`).

Neither Zone, AreaScheme nor type results constitute global holder exhaustion. Remaining types and other linked elements, collision resolution between all scopes, the actual assignment scheduler and opening voids still need typed coverage. No source stage here was compiled or run under paid grants.
