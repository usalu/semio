# Holed House slab depth source

The warm flat slab producer reads its placement and depth from the aggregate inferred solid bounds: placement uses `bounds.min.z - storey.elevation` and extrusion depth uses `bounds.max.z - bounds.min.z`. Its `slab_layers` computes a flat top from the storey elevation plus offset, stacks layer thicknesses in authored order and passes the raised planes and both outer and inner loops to `extrude_loops`. A layer may yield no mesh, so an arithmetic thickness or candidate plane range alone does not establish those actual bounds. The existing original mesh and IFC proof explicitly refuse holes.

Private `ifc-holed-slab-layer-extents` stages a bounded precursor bound to the exact original outer and single-hole cursors, same read, operation, generation, parent and issued storey levels. It checks one finite nonnegative layer per paid turn and retains candidate vertical plane extrema. It expressly does not assert a mesh exists and is not connected to the IFC extrusion receiver. Updates SHA-256 `d010e8ddbb7e1998d1fab321acfca622c81cb41635d6d9887a96c1a7df50110b`; inventory `1a6437d2e0353574b11e44115d21b0e7f3b79886e0c365280e679f002ec94ed8`. The source predecessor is the exact `zeu-house-bcf-slab-and-wall-layers` staged slab inference.

The private House fixture successor `ifc4-house-holed-layer-extents-test` stages foreign ring and ordinal checks, denied turns, retirement and bitwise comparison of the candidate extrema with the warm ground-slab solid bounds. Updates SHA `af45ffe6f1ac5dffc6e2f88cc2ee11cb63275a6f1689a9dc1b68e53a165bd87e`; inventory `bc76cd895d76f436ea94605c5663b27425e728ef807e6ee3b625da9361ed150a`. Both files passed independent Rust syntax parsing; they were not compiled or run. Even a passing House comparison would be fixture evidence, not authorization for other inputs.

A complete proof must bind actual terminal holed triangulation and extrusion output to this same source and aggregate the actual nonempty mesh bounds, preserving empty and failure semantics. Only that proof can authorize the exact IFC placement and depth under the original retained writer.

## Original holed flattening

The warm route flattens the outer ring and every hole in authored order before mesh cleanup, orientation and hole bridging. Private `ifc-holed-slab-flatten` stages an original-source cursor over the same allocation-free bulge sampling operation, excluding shared edge endpoints. Updates SHA-256 `c396b621c5e5a9367108360538e98a9fa775ae44cb799986af7cf256e0e5c0c3`; inventory `f86da4bee386ffef706a6242ccb6604f9d0a4cbf11141bf7f37c30efc88561f1`.

Successor `ifc-holed-slab-flat-rows` moves a fresh cursor into a source-bound paged owner, surveys the extent, replays the original source and holds a pending point across denied publication. Completed indexed rows remain under the original source and have controlled retirement. Updates SHA `56c0eb07e0ad742cd7c0a57c225ee4a06d098a29abaea3a460f759797b3c7654`; inventory `a8e2bdbc6f59778287ad93c3ec474987bb4946eb5ddf9e00a1e44014aa77d012`. Degenerate and multiple-hole inputs remain refused rather than reported as empty output.

The successor House regression `ifc-holed-slab-flat-rows-test` compares both actual outer and hole sequences for ground and upper slabs with ordinary `loops::flatten`, and stages denied, foreign and retirement checks. Updates SHA `d1d8750730d815748a156eea87d29599ef94e148c377f81c822258777268f1c9`; inventory `6fb116d0d6c7c6353a541b430c1e92755b9d147e5f9d571ed46fc3dab3a3cb91`. All staged files passed syntax parsing only; the Rust code and fixture were not compiled or run.

These rows are the raw inputs to the real mesh algorithm, not a triangle, mesh, or bound receipt. Bounded cleanup, orientation, Eberly hole bridging and complete ear clipping with original topology and empty/failure behavior are still required before terminal mesh bounds can authorize IFC depth.

## Mesh and triangulator orientation; bridge ray

Private `ifc-holed-slab-ring-layout` scans the paid original rows for the warm adjacent and closing dedup predicates, then maps the warm mesh-oriented order without copying. Inputs requiring deduplication are refused rather than reported as empty. Updates SHA-256 `b8f7de5a280aba7595fa9a198a2ced657043e9ce9a39f23de5361c2b117c1305`; inventory `c9ee5d7f40f0176489aa626b60ffb989be29ac3b4f218f475c4fef500322a123`.

`ifc-holed-slab-triangulation-layout` separately replays that mesh order with the triangulator's signed area fold, division by two and possible full reversal. Updates SHA `8ea18202828a3cb4238ab2a72bfb4483e8f6c496456a3154935c9724439c6ef5`; inventory `b267192242443ac669306ea8245e868c08d74e02b7f98781f19b417db66cf64c`. The respective House regression stages are `ifc-holed-slab-ring-layout-test` (updates `0e5d0414b2c237414ba2f9a126dd8908fa63ddf2576096f2d8dd8c393645ac81`) and `ifc-holed-slab-triangulation-layout-test` (updates `84f916196174180cf4a4ac30aa29c80be42ba46f60e6182d200485c49ef861bf`).

`ifc-holed-slab-bridge-ray` binds both terminal layouts to the same original slab, selects the first rightmost hole point with the warm strict tie rule, then scans the outer ray intersections with the warm endpoint and nearest-hit rules. It exposes only a ray candidate, including no hit; it does not assert that a bridge was installed. Updates SHA `053753fe3b14983cd71e47c909defaba387c04500f14be80d7793e5494450ac8`; inventory `632a5d4460849782a77b18f9275ea078c749adc95b43d5e4d143d6fd6677bbc1`. The House candidate regression `ifc-holed-slab-bridge-ray-test` updates SHA is `aba1b1086d1459a83f338e5fc675f971eb2d1c0585595b874a121307ee88be68`, inventory `fe044b6eaba39e22f9cb57cffe7cbbaa3a7af7f4a004f3da5f5993994910ba54`.

All staged Rust files passed syntax parsing only; none was compiled or run. Exact angular refinement, paid linked-node and duplicate edits, terminal ear clipping and extrusion output ownership remain before any actual mesh-bound claim.

## Angular bridge refinement

Private `ifc-holed-slab-bridge-refine` binds the completed ray candidate and both original triangulation layouts, then follows the warm endpoint and angular-refinement rules in paid turns. It retains strict rightmost and angular tie behavior, reads one candidate and its neighbours at a time, and returns only refined indices. No-hit and exact endpoint are represented as separate terminal branches; this stage does not install linked-node edits. Updates SHA-256 `f479a6c77c41c33d831cef103df73ad12e30f1899e13bd403878c2246f1862aa`; inventory `95048b2d863ded845951e028964772c76951b563f098b7c8ccb43430fe65968c`.

The successor `ifc-holed-slab-bridge-refine-test` stages House ground and upper slab comparison against a direct warm-rule calculation, denied admission and stepping, foreign ordinal rejection and retirement. Updates SHA `6fd366b1f70b5f97243a48a2b4d3f35c7192c7f4a716021aee7fb8efeb7d6cb2`; inventory `a5db511bdc302b9ce8c05ecfb4e7ffb38ada7aecaf73cc42ee76768b7672db78`. Both staged Rust files passed syntax parsing only; neither was compiled or run. The fixture does not establish coverage for no-hit, exact endpoint or a winning concave refinement. Paid node creation, duplicate and link edits, triangulation and mesh receipt remain.

## Original linked nodes

Private `ifc-holed-slab-bridge-nodes` stages the triangulator's two original cyclic rings in source-bound paged rows. Each retained node carries its point, original mesh-oriented triangulator vertex index, and previous/next node positions. It admits capacity for the two future bridge duplicates, retains a pending node on denial, and uses controlled source-bound retirement. The completed refined bridge candidate and both original layouts remain required. Updates SHA-256 `621857e2896da2e72d6e096312d6737978a1c604ea628b6a0282a68719bb24fa`; inventory `14950d4f7bb2e51bf696e40b47c5068df52bbd62ebdcecbd6aec7cdb71b264e3`.

The successor House regression `ifc-holed-slab-bridge-nodes-test` stages point and triangulator-index comparison, both ring cycles, denied grants, foreign ordinal and retirement. Updates SHA `6c405589a394e79909090eec2f905eddfe40cf908441ad2403ac0cbb694b7c61`; inventory `38c1831afc1421f9f02b86344f43d8edbe8ee95e23ac8065416eabaae06dda36`. Rust syntax parsing passed; neither stage was compiled or run.

No bridge links or duplicate nodes are published by this stage. The existing paid `EarClipRead` separates node positions from vertex indices; a later bounded adapter must preserve that distinction, especially for duplicates. The repository's three-row atomic replacement limit means the warm bridge's four original-link edits and two duplicate publications require a fenced intermediate owner and controlled cancellation, not partially visible topology.

## Fenced bridge topology

Private `ifc-holed-slab-bridge-links` stages the warm bridge's two duplicate nodes and four original link edits on the source-bound paged node owner. It validates a fixed snapshot of the original links, publishes duplicates into pre-admitted slots and applies two paid two-row commits. The raw and bridged node views are fenced between starting and completing those turns; cancellation retires the partial owner. A no-hit candidate retains the original separate cycles. Updates SHA-256 `6eeb56809553a5d5075baf3286665e7ac4e494e736126e12b0622f074b6c1aae`; inventory `0c6b668e3ee7453a98246589b350036535100df6067a1e27cbe862b33b6b9f47`.

The successor `ifc-holed-slab-bridge-links-test` stages House node-by-node topology comparison, linked-cycle validation, denied admission, partial visibility fencing and retirement during construction. Updates SHA `57f5c5a218ff58de28d597db310031c98181330a6ee23226627ea49fa85f014d`; inventory `898899aa7d9cbdb7e1ea5bb208124b5446e634417d03cc6b21932aa814160128`. Both Rust files passed syntax parsing only; neither was compiled or run. The House fixture does not establish no-hit coverage. The bounded `EarClipRead` adapter, terminal ear output and actual mesh/bounds ownership remain.

## Initial paid ear preview and application

Private `ifc-holed-slab-ear-preview` binds terminal bridge topology to the existing `EarClipper`. A fixed paid view keys nodes by position while preserving each original triangulator vertex index, including bridge duplicates. No-edit previews advance only after payment. Supported triangle-and-unlink plans apply two node edits atomically with an owned pending triangle, followed by paid page publication. Triangle reads are terminal-only and the original source owner retires the ear backing. Updates SHA-256 `f552ff0133aa6f3a1cb9f4566fb7a95a6e9f2e6954ddfdc879d46f1ff558d743`; inventory `1bacf29916bb1a13884df507de2f9233d30627c2042f94132bf4f9e41091a980`.

The successor `ifc-holed-slab-ear-preview-test` stages House denial, topology fencing and ear iteration; if the restricted cursor reaches terminal it compares every triangle with the ordinary triangulator, while an explicitly unsupported turn is accepted as refusal. Updates SHA `4f99f8444095115bd95598ffd908315785ed91cd27aa2ae20620c07943e8c4c9`; inventory `b43d8f3510840d46dd21fa5a0c2c7723650912f31a22f724d3f2588077ea4e87`. Syntax parsing passed; neither candidate nor test was compiled or run.

Collinear/deferred edits and fallback/split states are refused before mutation. The existing paid cursor must expose and fund those turns before full warm topology, no-hit coverage, actual mesh extrusion and source-bound bounds can be claimed. The House fixture's permissive refusal branch is not evidence that any triangle was emitted.

## Deferred ear turns and restoration

Private `ifc-holed-slab-ear-complete` adds bounded introspection for the existing ear cursor's fallback node and deferred-split triangle index. Its source-owned ear state admits paged deferred storage, atomically unlinks a collinear node while retaining its deferred edge, pops that edge in warm order, and atomically patches an existing triangle while retaining the appended split triangle for paid publication. Fallback uses the same fixed position-keyed `EarClipRead` snapshot. Original source checks and controlled retirement remain in force. Updates SHA-256 `c5954608ef017449f9e885536d1e46f70cb8bd50759888e28d9ec763c97b2c25`; inventory `7cfa2f8decbcd5a8cfeca28642d47a705cdf0fd2d4195f90420d6e65c66c8dd4`. The geometry cursor is a staged new file absent from the live tree; its exact predecessor is recorded in the manifest.

Successor `ifc-holed-slab-ear-complete-test` removes the earlier permissive refusal branch: the staged House fixture requires the actual terminal state and checks every output triangle against the ordinary triangulator. Updates SHA `5dea3dc35d61c18592bd00f6017ce9dfc2c114a2f52cfeb48c72090001663a22`; inventory `471ab470c6df55864e212abde0507e21f4b04e731198db375dadf04c50615ef9`. All changed Rust files passed syntax parsing only; neither production nor test was compiled or run. The fixture has not established which deferred, split or fallback cases actually execute. The earlier unholed ear owner supports only push/unlink and assumes node position equals vertex index; this stage reuses the shared cursor and atomic storage operations while preserving duplicate node identities.

Terminal triangles are still not a slab mesh or aggregate bounds. Curved/duplicate cleanup outside the admitted subset, source-funded extrusion and mounted export remain separate work.

## Actual holed extrusion and bounds candidate

Private `ifc-holed-slab-extrusion` binds a terminal original ear result, both original ring layouts and original storey levels. It stages the warm order of cap bottom/top triangles, then outer and hole sides for each active layer. Each accepted triangle updates the same layer volume and bounds arithmetic. Zero, tiny or nonfinite layers remain refused. Updates SHA-256 `a3dacaacdcf900b1c26fc03429952b258c8fd81cfba02b8a757f7ff25fc35514`; inventory `5214f4f50850acd6233778260a8b1855df3c029322e374ec914dad59d31735ed`.

Successor `ifc-holed-slab-mesh` retains actual triangle and completed-layer rows in paid pages, including a pending row on denied publication; updates `8f700eefd817f463da97643a96aedeca2c921bde05ebce86230d68baa9bf54fc`, inventory `68761a365911c2a2668a69bb83537980820f6975f7dde702eedf573b3a7e5329`. `ifc-holed-slab-bounds` scans only that terminal original mesh's actual layer summaries, rejects an empty aggregate and computes placement and extrusion depth from its bounds; updates `6de140bdb5c35f3d3deaab068290300adb2857fd3538802cd7f518df63ccba33`, inventory `f2b4ba5b39d081499cdd529d92b201b56141722bfb850c55ebc211d360ce376f`.

The successor `ifc-holed-slab-bounds-test` stages bitwise comparison of all triangle positions, layer summaries and inferred bounds for House ground and upper slabs, plus denied turns and partial-owner retirement. It checks the external Three.js case's 396 triangles per layer and bounding coordinates. Updates SHA `04c7392809162da70707641fa2c9a4bf8b770c8644002ab9b0b9afb6fd082c74`, inventory `2e6cacaa5ef0d888b82bfbaa731b0689fbc65d7487819415a0a8abb795da7cf8`. The separate Three.js result validates its own pinned House source and geometric invariants; it has not executed this staged Rust. All changed Rust files passed syntax parsing only; neither production nor regression was compiled or run. The chain is private, unmounted, and its single-hole/no-dedup/positive-layer admission remains restricted.

## Original mesh datums to retained IFC profile

Private `ifc-holed-slab-datums-proof` adds exact bitwise verification of placement and depth against the same completed original holed mesh proof. Updates SHA-256 `569a994ccb7613b425a3f81d59cb2915523b27cde840beed6ab67d19d7af25fb`; inventory `e3c34091d3f3de248e20054c8418beae3b9f71ebf38247f0a6eb5d07b2089044`. `ifc-holed-slab-ifc-datums` admits a fixed, private placement/depth donor solely from that proof, rechecking original read, ordinal, operation, generation and parent; updates `9d55876e0bbabbdd60f0ee844be3e1f389cecedbe54f970a742e6cb5689fb0a9`, inventory `c422fd311091ea61bab689bb3a381ba86963985f3eff07109cc7f4b6b2ecca06`.

`ifc-holed-slab-profile-datums` stages the next same-writer handoff, binding that donor to the retained voided-profile receipt only after ring backing retirement and under the same source and operation. Updates SHA `e4cfb0c4c67a34dcc9c965e9fa7126735bcf8e675d3d1ed9a32834caf37fa685`; inventory `f4cf2f85edf06b98858b8f6ef342f75c9a71e12a276a025b93b6f2e3c078683a`. The lower House proof fixture `ifc-holed-slab-datums-proof-test` checks matching and mismatched values, foreign ordinal and operation; updates `a5b815ffd3678bc412b5b17a77d3ed6cb777a1f75b586bc896d8c00e70aa9425`, inventory `c1e7b7d176b2dde6d1da254f89267375b2d723d4764c37907988d4c090904239`. All changed Rust files passed syntax parsing only; neither production nor test was compiled or run, and the cross-crate writer handoff lacks a complete fixture.

The warm producer emits slab placement before outer/profile rows. This private prototype has already emitted the profile before binding its bounds, so it cannot be mounted as a byte-order-equivalent slab producer. The producer order must be reorganized before row emission, and actual position, body/product and ordinal advancement must remain source-funded and fenced.


## Private placement-order prototype

`ifc-holed-slab-placement-start` pins updates SHA-256 `991a3c9a96c1d809edd783ce911b9514fb8db93abc9d66b760eb578eaa37ccaa`. It prepares source-bound mesh datums against the retained storey before a paid 3D point, requires a writer-issued placement receipt before beginning the outer profile, and moves the same datum into the profile handoff. This remains an experimental, non-composable stage: axis3 and local placement producers, successful owner retirement, and an executed regression are missing. The receiver cannot yet be produced, so the fence fails closed. The earlier syntax-only parse applies before restoration of the existing cancellation guard; no type check or mounted execution was performed.

A complete next producer must preserve ordinary `once` reuse of IFCAXIS2PLACEMENT3D, including both existing warm shared entries and paid issued entries, and must commit the local-placement row relative to the exact retained storey placement. Its output receipt and retirement need pre-admission in the same writer turn.


## Private placement producer continuation

The successor chain is `ifc-holed-slab-placement-axis3` (updates `9c3dba9a1363285f4541bcf06fa60c5ab2ce3d34088e157aea2ff1420fb5f75c`), `ifc-holed-slab-placement-local` (`7bbf5c332ca3df7aab7c8a3ab8626dcb26b235016cf8046cf18f75a9007f976e`), `ifc-holed-slab-placement-names` (`dfbd771634bc692c1fbd24bf0eb8c56833051f123df2d33696e833d01abe0a90`), `ifc-holed-slab-placement-commit` (`9a96ee1046f3a4bde3ac9821917ecd4a67a02dbda650e9766ec4d46e569ac69d`), and `ifc-holed-slab-placement-handoff` (`1cb14e33cb406e69fb9f463deef75a9d1cb4f38da8f10cb73f491aa3e4fd6f99`). The writer regression successor `ifc-holed-slab-placement-writer-test` is `835dfbee100aaf98a2b25845a522aa64df4f4d95e23e3d3eb988252594dad362`.

The staged continuation checks the original datum and exact retained storey on each turn, commits point, shared axis and storey-relative local placement in order, and hands the original datum and actual writer receipt to the profile before retiring the preparatory owner. A staged writer-only test covers denied output, cache reuse, source row mismatch, order and retirement. Rust syntax parsing passed for the axis, local, commit, handoff and writer-test stages; no Rust type check or test execution was performed. The fixture does not establish original-source authority. This remains private and unmounted pending a complete same-source House regression and review of allocation and cancellation effects.


## Private source-bound extrusion continuation

`ifc-holed-slab-body-donors` updates `ee40c8f82edca6c5b9aa25d2caf25014590b1a32edc2260e62dc9e98695656f5`; `ifc-holed-slab-body-extrusion` updates `bbe9edcd58857dced4408ed15bd6fde1897afffe0cef0844d3d0562f37f34d1d`; writer test successor `ifc-holed-slab-body-writer-test` updates `521f2426090d43edbc45b00cb4281bd3d3ecf23c05c5a622cfd84911186fa0e1`. Every body turn revalidates the original mesh datum, operation, generation and parent, waits for successful ring and placement retirement, and emits or reuses the upward direction before its retained extrusion. Replay after completion publishes no new row. The profile, placement and extrusion remain source-owned pending a real representation/product consumer; normal slab ordinal advancement is not implemented. Cancellation retires the profile owner under its existing controlled path; successful final retirement must follow a future actual receipt handoff.

Rust syntax parsing passed for all three stages. The writer-only test stages row parity, denied grant, direction refusal and replay assertions; it has not been compiled or run and is not an original-source fixture. The lower House fixture verifies original holed mesh triangles and bounds, but no current upper fixture drives the entire same-source placement-to-extrusion chain. Parent independently checked two historical House captures with IfcOpenShell 0.8.4.post1; those external rows do not prove this candidate executes. No live product source changed.


## Private representation and product precursor

The source-checked shape and definition stages are `ifc-holed-slab-body-representation-writer` updates `19bdfc4e02e0fbb92d128c985212c92f78b15099be09d7d4455ab3febf867638`, `ifc-holed-slab-representation-donors` updates `c0995159f2db715d905dd23a8f8ab223202d1dad9bb79fffa3b0669f59c9aa3e`, and `ifc-holed-slab-body-representation` updates `92c1f0f6bec45918ff896478facc17417ada8f2401fdfae67ad02b7f653a302f`. Their retained receipts bind extrusion to representation to product definition; the staged structural test `ifc-holed-slab-representation-test` updates `1da3718f20cc9f52b222f04193d6c3dba323437573d805bb4ca663144aa88bdb` covers denial, consecutive order, warm value parity and replay.

`ifc-house-body-order-vectors.json` and `ifc-house-body-order-oracle.py` record two pinned historical files. An independent IfcOpenShell check reported by the parent in run `20261212T130742469Z-34531-gsfqcf` checked their links and row types: ground #1927–1930 and upper #1953–1956 are extrusion, body representation, product definition and slab. This is historical output rather than execution of the staged candidate.

The next private product precursor computes the canonical slab GlobalId incrementally after the definition receipt: `ifc-holed-slab-product-guid-test` updates `0cf8bd9d2cc8b3113b4ea398a8e18a0c5b6de161f5e3ec3eb7092b6f0a89ba7b`, and source-bound root owner `ifc-holed-slab-product-guid-byte-owner` updates `2d6174b39027155be14c2f8c68403d8544403e2ac5b8db7b6cea56ba739df803`. An independent Python FNV/base-64 calculation matched both historical slab GlobalIds; its inputs were the actual slab IDs. Syntax parsing passed; staged Rust tests remain uncompiled and unexecuted. Product text and row, final receipt handoff, links and slab ordinal advancement remain open. No mount or publication was performed.


## Private source-owned slab product row

`ifc-holed-slab-product-writer` updates `6024ba5d2affa2b250e75c23d8acdeb7210eb4d4d462185a669bffc78a38bd26`, `ifc-holed-slab-product-donors` updates `04a446e80db799d95ecaf8a50cad4b0e4d9053039575d81930cfb052b903abec`, and `ifc-holed-slab-product-row` updates `31cb98b1f6e7d203644cec1712c3b9a7d8786f089ef1bd565f6ef1a40c6eb5ad` stage the next exact warm row. The original slab name and tag, sealed original GlobalId, actual placement and definition receipts and writer owner are rechecked before append. The resulting product receiver remains within the original source owner and replay cannot append another row.

A writer-only staged test `ifc-holed-slab-product-row-test` updates `3309cb7fde066d306d07d4e86d55af31feb92881a72bac32a15d7591e389d874` includes denial, wrong-name refusal, warm row parity, replay and receipt retirement; it fabricates structural inputs and does not prove original-source authority. All four files passed syntax parsing; no Rust compilation or test execution was performed. Successful retirement of the full product owner remains blocked on genuine containment, type/material/quantity handoff and source-bound slab ordinal advancement. No live product source changed.


## Private source-owned product handoff

`ifc-holed-slab-product-link-handoff` updates `15a7210a01a82f99b5ea5f484cbc68ea568bb4dfc5779ca166a6c9554b15ece6` moves the actual product receiver and original datum into a single source-bound link owner under admission, then retires the prior profile backing. Repeated handoff verifies the same source, datum and receipt. Cancellation retires the link owner without advancing the slab; another slab and final document remain fenced.

`ifc-holed-slab-containment-events` updates `8ba2423a09f4fb625590480634f89c02526214136ab975b7e72748e6b41754d5` prepares and verifies two paged `InferenceValues` inputs in warm order: element identity and containment, bound to the exact original ordinal and committed product ID. It supports paid cancellation and does not apply the inputs to the warm maps. No actual containment, type, material or quantity handoff or ordinal advancement is claimed. Warm map node allocation and an actual paid consumer remain necessary; the independently observed immediate material-usage row must also precede the next product.

Both stages passed syntax parsing only. A source-backed end-to-end handoff and denial/retirement regression is still missing, as are compilation and execution. Historical capture checking from parent run `20261212T131805186Z-43068-p7puow` verifies the intended slab containment, type, three material layers and immediate usage rows, but does not execute this candidate. No live product source changed.


## Private immediate slab material usage

The typed writer precursor `ifc-holed-slab-material-usage-witness` updates `fbafacab1f1cbefc75b3cd627f505c5fb595c61a0073b82e54c261585db81bc6`; test successor `ifc-holed-slab-material-replay-test` updates `b654d46466ba86576e82ff222c5aa3cd7cd72f818888e504171970f623063236`. The writer requires the exact separately retained canonical authored-thickness decimal on both append and replay, besides the product and material-set rows and schema-specific arguments. The staged test includes denial, wrong set, wrong thickness, replay and warm row comparison for IFC2X3 and IFC4; no test has been executed.

The root `ifc-holed-slab-material-usage-fenced` updates `023048a98615554aa47d7b16ef8f37b58f6253b05f43539f3f3b6ff22567943f` folds the original authored layer thickness incrementally and pays a source key, but deliberately stops before the warm-map lookup. It cannot emit the usage row until genuine graph custody is resolved. `ifc-slab-layer-pair-owner-check` updates `80b90edd112c0f3f08f4237203cffbc521ea9e1074c4eaa30ce58ddf6c35af03` separately checks the original read, key, completed typed authoring receipt and actual type/set row kinds within the retained authoring writer. It returns only a paid Boolean and does not transfer IDs or prove that this is the geometry writer. Its source-fixture assertions are staged, uncompiled and unexecuted. The root, writer witness and source-owner check passed syntax parsing. No live product source changed.


## Original graph custody and cancellation boundary

On exact `zgk`, private `ifc-original-custody-retirement-guards` updates `ce24fe618e9d721787a1da9939707cce6ab1369c2839e8ee70f1061592631178` retains the entire original export carrier, source loan, writer and receipt inventory in a staged shell with no second graph. The staged source fixture transfers after admission, resumes the existing authoring prefix on the original writer, exercises foreign-operation refusal, and closes the carrier before retiring the shell. Its carrier and paged containment owners explicitly refuse generic retirement until their source-bound loan or pages are closed. Rust syntax parsing passed; neither compilation nor fixture execution occurred.

The mounted `ModelExportWork` has no caller for this carrier, creates an ordinary `StagedExport`, and queries generic writer `selected_demand` before its close step. The original authoring writer exposes `close_slot` but no matching external next-demand selector: the close implementation contains 1,090 lines, 136 retained-item charge sites and 60 child `selected_demand` sites. A real mount must share an exact selector between this close owner and the editor scheduler, pre-close carrier and paged inputs while the source read remains live, then retire the staged shell. Geometry methods still address the separate ordinary `staged.ifc`, and have not been retargeted to the original graph. This is a private transferable custody prerequisite, not a joined geometry writer or a production driver.


## Original writer close suffix

`ifc-original-close-tail-selector` updates `f4fa186df89b4da9bb0d1b9b5e0156ac7b573374ebe7637d2fb28b13f395f309` and successor `ifc-original-close-writer-selector` updates `b9b992990756cdc6b9d8d0d5435e119ea9fd7d0ce7225bb6fb7910d37ba9b1a1` stage a shared selected demand/action for the original IFC writer’s final controlled writer retirement and original source-loan return. Inline state flags are charged before transition. The existing original-source fixture is extended with zero-grant denial and retry checks. The suffix returns no quote before the preceding close states have drained and the writer-suffix flag is admitted; it is not a full close-demand implementation.

The successor passed syntax parsing. The fixture has not been compiled or run. The mounted editor cannot use the suffix alone: its scheduler must first quote and run every preceding authoring close action, then explicitly pre-close this original graph while retaining the source read. No production mount or live product edit was made.


## Exact storey close selector on zgp

`ifc-original-close-storey-selector` updates `987fdd3af85df3ede53cc1397c25b882e17878908568d660a1cbb515587f867a` rebases the writer/source suffix onto the exact zgp writer and adds a shared selected demand/action for initial close and the preceding storey inventory: receipt vector transfer, its controlled cursor and clear, the active storey cursor transfer and clear, and a paid completion flag. The staged original-source storey fixture checks denied initial close and the exact first inventory transfer quote. Syntax parsing passed; there was no Rust compilation or fixture execution.

The public selector returns no quote across the still-unconverted authoring close states between storeys and writer suffix. A production scheduler cannot yet retire the entire original graph from these partial quotes; the source read must remain live throughout eventual original-loan closure. No live product source changed.


## Spatial and opening close selection on zgr

`ifc-original-close-spatial-selector` updates `9c93bb10860e676e7a2b7d296b701524d7d5966d0095e4376f152b9799c329c2` uses shared typed owner/cursor selection and execution for site boundary, site placement and spatial project, plus the project-link clear. Its successor `ifc-original-close-opening-selector` updates `2b22964899e2ef08ac0ed0003a428138e87edf5f6a6e630f0664ffa1c2a051f7` uses a corresponding shared vector helper for door receipts and the owner/cursor helper for door and window details and dimensions. Both retain original close order and the actual denial/rollback behavior.

The original-source fixture stages quote assertions for site and door transfers; both files passed syntax parsing. There was no Rust compilation or test execution. The next unquoted state is beam profile, followed by additional authoring states; no complete cancellation or mount is claimed. No live product source changed.


## Layer and classification close selection on zgt

`ifc-original-close-layer-selector` updates `579bfb15414093d969ee5e04f759631b94f677bd93f22cd3623714de03a7613c` extends the exact shared selected action through thirteen beam, column, layered type and material owner/vector states. Its successor `ifc-original-close-classification-selector` updates `6bac89871c2bc0cddd4091e495c900bfe6d82e6e88a23d19df9f4aab1356db09` covers classification arrays, inline keys/cursors and declaration, using a fixed-array selector/executor that preserves reverse order and rollback. Staged original-source fixture assertions cover beam, slab and classification quotes. Both source stages passed syntax parsing; no Rust compilation or fixture execution occurred. The next unquoted state is the window set; no complete close or mount is claimed.


## Full selector candidate and editor cancellation hook

`ifc-original-close-complete-selector` updates `7105d6dbc8fe130ea9041440115da82cd3ae5c8368a155ee561ab23a0d565cf5`, and successor `ifc-original-close-exact-selector` updates `cdefd0e07bd64fd67ac8e56bbf195cdca17097540f123ac0f99e2ce0bab05f78`, cover library, unit assignment and forward-ordered unit donors, subcontexts, context, north, axis and origin, joining the previously selected writer and source suffix. The selector returns a real selected demand or invariant error. The staged source fixture quotes every close turn. Its translation script checked original copy expressions and the forward-order predicates.

`ifc-editor-carrier-close-root` updates `c4549d7f3461b0036a36e2c0461e7a5e45d5c0db152a01a28e00ad1799cc72ee`, with test successor `ifc-editor-carrier-close-root-test` updates `07e466ba80bead8b5b78f029015321c0cb6a5ac0c0d995e77addff8f505fdbee`, retains the original authoring carrier and exposes its actual selected close demand without a second graph. `ifc-editor-carrier-close-driver` updates `6058626f9ba097c19a38d1c0e5c761c905012a4f449ec0d51b1b3d55f6c37ea3` stages a ModelExportWork-specific cancellation arm that keeps the original read alive through carrier close, then resumes ordinary writer retirement. It leaves the successful export constructor and ExportSheets close arm unchanged. The source fixture stages denied close, stable quote and full original close checks; the editor arm has no direct fixture yet.

All relevant staged files passed syntax parsing. Neither the full selector nor the carrier/editor integration has been type-checked or executed; the normal editor still does not install an original carrier. These are private candidates requiring source-bound and cancellation validation before use. No live product source changed.


## Exact-grant cancellation fixtures and admission route

`ifc-original-close-exact-grant-test` updates `734df436057685fe6c377b6ded9621317fa72c976629abea08f36d567e70c82c` stages original-writer closure with one item and exactly the selected copy, capacity, release and depth for each turn. It re-quotes using that actual copy budget, and stages zero-grant stable-selection checks at both source-loan and final owner-slot states. `ifc-editor-carrier-exact-grant-test` updates `62a58b94028d758fcf3a13918caa66f62d1f3f0e2b7e7b47340ae0b233e308d3` stages the equivalent controlled-root carrier closure and denial check. Both parsed successfully; neither was compiled or run, so they do not prove the quotes yet.

The actual editor has a source-authorized admission opportunity after `snapshot_read.take_current` installs its controlled read and returns a progress turn, before either ordinary `StagedExport::new_issued` site. The following turn checks the source context, generation, canonical revision and exact snapshot. A distinct explicit preparation state could create and bind the original writer under that same source, then install its ready carrier into the graph-free shell. No such issuer or completion path exists today: ordinary geometry requires `staged.ifc`, and cold slab refusal remains active. Automatically substituting the carrier would break the normal path; no successful export was redirected.
