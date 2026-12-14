# IFC House Material Prefix at Row 90

The pinned House snapshot (SHA-256 `739888a95a3e846ebf2c05f64c93d4daf098527bfcff26eb01f72a4d69c15a7b`) orders `m-brick` first. Its authored name is Clay Block, category Masonry, density 800, conductivity 0.14, specific heat 1000 and RGB 0.7/0.35/0.25. The historical House IFC capture has SHA-256 `086009f7b431d1599100a2f9360da21428ac8a69122a747503e6777c07043195` and rows 90–101 are the material, mass density, common properties, thermal properties and five authoring properties respectively. Row 90 is `IFCMATERIAL('Clay Block',$,'Masonry')`; rows 91–92 are `IFCPROPERTYSINGLEVALUE('MassDensity',$,IFCMASSDENSITYMEASURE(800.),$)` and `IFCMATERIALPROPERTIES('Pset_MaterialCommon',$,(#91),#90)`.

The ordinary IFC data emitter iterates the authored material map in order, publishes the material, then inserts the authored key and actual allocated row ID into `links.material_defs`. Later layer construction looks up each authored layer material through that map. The existing zcj private writer does not own this mapping. Its existing classification donor covers different argument shapes; the material category is currently obtained by allocating `format!("{:?}", material.category)`. The next sound incremental owner therefore needs a source-bound indexed material read, paid category/name and numeric payload donors, a retained source-key-to-actual-ID owner, ordered row admission and controlled retirement. A fixed House ID, a naked mutable map, or emitting #90 while treating the lookup as complete would not establish that ownership.

No successor source stage was produced or compiler run. The useful next implementation is a private material cursor that keeps the actual source-issued key and assigned ID, admits the per-row values and map storage, and refuses progress or publication across a changed source or denied effect; its first regression should compare the authored values and emitted rows with this capture and exercise denial/retirement.

## Private successor

`🗑️generated/zck-material` adds a paid donor for the first material, a source-indexed receipt containing the actual admitted row ID, a lookup that revalidates the issued read, key and row, and controlled donor/receipt retirement. It exposes no graph or raw mutable map. The staged existing Rust owner regression now exercises denied admission, warm row parity, successful and wrong-key lookup, and retirement. It was not run: no compiler or build was admitted. The language-neutral fixture is `ifc-house-material-090.json`; the source and captured row were independently checked with Node. The work stops at the first material; numeric material properties, the remaining inventory and a scalable complete lookup owner are not implemented.

Writer postimage SHA-256: `0ec56bf3950abcf599d6d3f3b55c89ee074be86a44d361565f29f11218212de7`. Snapshot postimage SHA-256: `0fd228782d3186cad00d0c772543d85b68129d4591792469155d3faebd11c415`.

## Density and common properties successor

`🗑️generated/zcl-material-receipts` replaces the single receipt with an ordered, source-indexed retained sequence. It reserves the sequence backing before committing the actual writer row and retires the allocation under the original loan. Only the first source position is wired so far.

`🗑️generated/zcm-material-common` adds the authored density projection, a paid typed-decimal donor using the same real normalization and Part21 decimal preparation as the warm writer, and a common-properties donor using actual receipt IDs. Both rows are committed in order and the private donors are controlled-retired. Its existing Rust owner regression was extended for denied admission, warm parity and retirement; it was not run. The two staged Rust files parse without errors using the existing third-party web-tree-sitter Rust grammar. The actual House density and rows 91–92 were checked against the pinned source and capture. No compiler or Cargo build was run.

Writer postimage SHA-256: `277b1b75d5d31018d45735ba9d06f22150859ac264a9921f1d34cfed1d5b0ff2`. Snapshot postimage SHA-256: `0159ff7a4c8ac4cfb9880712af0ddbbab7fc5b6892136c6c5a7f18786a571b39`. Remaining work includes the thermal and authoring rows, later materials, and a complete key lookup over all admitted source-indexed receipts.

## Thermal successor

`🗑️generated/zcn-material-thermal` advances the source-bound first-material cursor to conductivity, specific heat and the thermal property set. It uses the same paid decimal materializer as density, reserves the two-reference list, and records the actual writer IDs in the source-indexed receipt. The existing Rust owner regression now covers grant denial, warm parity of all three rows and controlled cleanup. The staged Rust files parse without errors with the existing third-party Rust tree-sitter grammar; the pinned House source and historical rows 93–95 match the language-neutral fixture. No compiler or Cargo regression was run.

Writer postimage SHA-256: `3bc6f363daaa5380daf6180edffb5bb2a9303f1ddb9c6e2ed857edbf90e8bcf9`. Snapshot postimage SHA-256: `7bb3222984089891e988dd9a6d04c19b5c20ef7bbcaf5e7570ab8a4dff4a7e4f`. This successor covers only the first material through row 95; authoring properties, later materials and a complete lookup remain unfinished.

## Authoring successor

`🗑️generated/zco-material-authoring` advances the first material through rows 96–101. It reads the authored source key, category and RGB values under the same bound source, uses the paid IFC label and decimal donors, retains five actual property IDs and emits their ordered authoring property set. The staged Rust regression covers denial and warm parity; it was not run. Both staged Rust files parse without errors with the existing third-party Rust tree-sitter grammar, and the House source and historical rows 96–101 match the language-neutral fixture. No compiler or Cargo build was run.

Writer postimage SHA-256: `44b8d175fc69b2b02b6923d2041bc08dbb483dd142fd795a68e16fc6d6669581`. Snapshot postimage SHA-256: `8e16ea9b79665e387d6b322460a2f85c02c2b736eae4853eb823a1caa4da10f0`. The next warm row is #102 for source index 1, `m-ceramic`: `IFCMATERIAL('Ceramic Tile',$,'Finish')`. The current first-only cursor and its append predecessor guard need generalization to resume after #101; the receipt sequence already admits backing by source index.

## Indexed inventory successor

`🗑️generated/zcp-material-inventory` generalizes the material, lookup, common, thermal and authoring phases to a source index and adds an inventory cursor. The cursor advances only after the preceding source-issued receipt has its completed authoring set. It funds indexed source reads and cursor transitions, reserves receipt backing before publication, and retires the prior donor before reuse. The source projection supplies the inventory length. A staged Rust owner regression now drives two distinct materials, checks a skipped source position and denied advancement, compares all second-material rows against the warm writer, resolves the issued material ID and retires the owner. It was not run.

Both staged Rust files parse without errors with the existing third-party Rust tree-sitter grammar. The 13 sorted House material keys, names and categories match the historical capture at each 12-row boundary. This checks source order and captured material rows; it does not prove execution of the full cursor. No compiler or Cargo build was run.

Writer postimage SHA-256: `d6820b0265d4ff79ee07940ef17dc9ab5fff61ff5743ae432cf3dea11185227d`. Snapshot postimage SHA-256: `2879855305f1a5ff09521d2a3b8245f88cb6f557094bc9b1244163efecfcecdb`. This remains a private, uncompiled stage with no warm-export adoption.

## Issued carrier continuation

`🗑️generated/zcq-carrier-material` connects the indexed material inventory to `OriginalIfcExportCarrier`, which retains the source-bound writer, receipts and original loan. Its new bounded House prefix driver sequences the existing issued units, library, template and classification phases, then the material inventory, charging each phase transition. The writer now refuses the material inventory before classification completion even if the source inventory is empty. The carrier’s existing controlled retirement retains and retires the writer and its receipts. The staged carrier regression checks early refusal, a denied transition, resumed phase advancement and retirement. It was not run; both staged Rust files parse without errors with the existing third-party Rust tree-sitter grammar.

This connects the issued producers within the private carrier. The mounted `StagedExport::step_issued` still owns a separate ordinary writer, and no application call site invokes this new carrier driver; no mounted IFC output or complete material-to-product graph is claimed. No compiler or Cargo build was run.

Writer postimage SHA-256: `cecd354a61235fefe5db0ab176f8bc5ded44e745bac302db77519833d59e6625`. IFC root postimage SHA-256: `9159ea0be0b523336380904badbc13ce455ea8dac88ff519eb7fedd1dee78bb2`. After the 13 materials, historical House row #246 is `IFCPROPERTYSINGLEVALUE('LayerFunctions',$,IFCLABEL('Finish,Structure,Insulation,Finish'),$)`, sourced from the first sorted wall type `wt-attic-34`. Its property set, wall type, and material-layer rows follow; their paid graph and receipt-based material-reference lookup remain to be implemented.

## First wall-type row and material lookup

`🗑️generated/zcr-wall-functions` continues exact `zcq-carrier-material` without mounting it. It projects the first authored wall type and its layer functions, incrementally retains the comma-separated function text, and emits the warm `LayerFunctions` IFC label using the existing paid typed-label donor. The private wall cursor holds the emitted ID and retires under the original loan. Its next step scans the source-indexed issued material receipts, one funded candidate at a time, to resolve the first wall layer; it stores only a validated issued ID. Carrier forwarding retains the same source and loan. The staged regression covers denied progress, warm row parity, indexed lookup and retirement; it was not run. All three staged Rust files parse without errors with the existing third-party Rust tree-sitter grammar. No compiler or Cargo build was run.

The House source first wall type is `wt-attic-34`, whose functions join to `Finish,Structure,Insulation,Finish`, matching captured row #246. Its first layer names `m-plaster`, source material index 8, whose captured issued material row is #186 and which the later warm layer row #249 references. The property set #247, wall type #248 and actual IFC material-layer publication #249 onward remain unfinished. The mounted exporter remains separate.

Writer postimage SHA-256: `234169326eab4270f91d5295fd80085f8138e292622ffcb3db94b93400c0d88b`. Snapshot postimage SHA-256: `88df49dab6ff6e18b802b42f6211038d007af21f6289d28ab3bfa6272dd2370b`. IFC root postimage SHA-256: `14c0f4d9f4bae553c67cd9a81117838379d7ccfb76ce92d07c9f15cc8e85c30c`.

## First wall property set and type

`🗑️generated/zcs-wall-rooted` continues exact `zcr-wall-functions` with source-bound property set #247 and wall type #248. It computes the rooted GUIDs incrementally from the authored wall key, admits the owned arguments and one-reference lists, validates the preceding issued rows, retains both actual IDs in the wall cursor, and retires the cursor with the original loan. Carrier forwarding does not mount or publish the graph. The path refuses authored extra wall property sets or a template named `Semio_Authoring`; the source projection also limits the root property map to eight entries while the absence check is funded in resumable increments. The pinned House has seven entries and satisfies these guards.

The staged Rust regression covers denied progress and compares both rows with the ordinary writer; it was not run. The three staged Rust files parse without errors with the existing third-party Rust tree-sitter grammar. An independent JavaScript implementation of the warm GUID algorithm matched captured House GUIDs `1vp8nuvR_dk0Rj4FQwI2ee` and `3Up_A2Ur5$LucaSLh4aoNn`. No compiler or Cargo build was run. Actual material-layer rows, links and mounted exporter integration remain unfinished.

Writer postimage SHA-256: `c99b21cfa8da382e7b3f17cd530ac55ad5df3b7e7d191ee8d1174199a104bec1`. Snapshot postimage SHA-256: `bbe30a5a27a2f5668908fda924a7bd029e85b56936ba2c79c9ed281e4af336aa`. IFC root postimage SHA-256: `bc008737758f43d8a2f3a472823b0708b2cc000f60f5679d7b52403438423e39`.

## First wall material layers and set

`🗑️generated/zct-wall-layers` continues exact `zcs-wall-rooted` through the first wall's authored material-layer rows and layer set. It resolves every layer key against the original-source-indexed issued material receipts, admits thickness decimals with the existing paid Part21 path, publishes layers in source order, validates the completed layer-set references one per turn, and retains the actual layer-set/wall-type ID pair for the later association. The entire cursor, partial donors, receipts and pair retire under the original loan. Carrier forwarding does not mount or publish the graph. The retained pair is not an emitted IFC relationship.

The staged Rust regression covers denied progress, warm row parity, retained association and retirement; it was not run. All three staged Rust files parse without errors with the existing third-party Rust tree-sitter grammar. Independent House source/capture checks confirm the layer material IDs #186, #234, #138 and #234, authored thicknesses 0.016, 0.1, 0.2 and 0.024, row order #249–252, and layer set #253. No compiler or Cargo build was run. Subsequent wall types, relation emission and mounted exporter integration remain unfinished.

Writer postimage SHA-256: `d4fecfcc1ffc857a22f5eb4d05e0c03627f10f132f34649394c1c66cb61ab355`. Snapshot postimage SHA-256: `194695455d97d46200f19c83acf6fffaf96fd9b977cb705d8049025c04402510`. IFC root postimage SHA-256: `63d50c693677dfa3befbacc2748b053f2fc512d035a32aca38231b9c20152b7e`.

## Indexed wall inventory

`🗑️generated/zcu-wall-inventory` continues exact `zct-wall-layers` with source-indexed wall phases and a paid inventory cursor. It retains each actual wall type and optional layer-set/type pair in source order, checks the preceding receipt before writing the next wall, and incrementally retires each completed temporary wall cursor under the original loan. The carrier exposes this private continuation; the mounted exporter is unchanged. The staged regression covers two source positions, skipped-index refusal, denied progress, warm row parity, retained pairs and retirement; it was not run. The three staged Rust files parse without errors with the existing third-party Rust tree-sitter grammar. No compiler or Cargo build was run.

An independent source-derived reconstruction matched captured IFC rows #246–265 exactly for the first three House wall types. The fourth, `wt-ext-37`, has an extra authored `Pset_WallCommon`; the current private path can emit its #266 LayerFunctions row and then deliberately refuses before #267 until extra property sets and their template links are funded. Thus the full six-wall inventory is not complete.

Writer postimage SHA-256: `018eb2fb8fc6b853479206f80b3b1609f20b1ff6c3551ee381cdefa643eaa1ac`. Snapshot postimage SHA-256: `9b79a665222cc3f8b70b79315d129ef0ece2a54d4f5a5dc10f40fffe36f2bc78`. IFC root postimage SHA-256: `92ae150cdf8e09f6629ca2fba507398c2bda7fd9584da38b8c92440cb46f6f6b`.

## Extra wall property set

`🗑️generated/zcv-wall-name-fix` corrects the duplicate indexed wall authoring-set method name introduced in zcu, leaving the template-library method distinct. `🗑️generated/zcw-wall-extra-header` then permits the ordinary authoring set for a wall with one extra set while still refusing its wall type. `🗑️generated/zcx-wall-extra-set` continues with the exact supported source shape: one `Pset_WallCommon` containing sorted Text `FireRating`, Boolean `IsExternal` and Real `ThermalTransmittance`. It captures the actual source values under bounded paid work, emits the three typed rows and rooted property set, and retains the issued template/set ID pair for later relationship emission. The cursor and link remain private and retire with the original loan. The wall type still refuses an extra set, so #272 and the full wall inventory are not complete.

The staged regression exercises the source-bound partial continuation and compares the extra rows to the ordinary writer; it was not run. All three staged Rust files parse without errors with the existing third-party Rust tree-sitter grammar, and an AST pass found no duplicate method names within the staged writer and carrier impls. Independent source/capture checks verified House rows #267–271 and GUID `2um2VT64mRhsekjnTj2BpN`. No compiler or Cargo build was run.

Writer postimage SHA-256: `a841e7c380ec56e0cf47362b6058b6b7743f0416a3e151eac9c0d248b126349b`. Snapshot postimage SHA-256: `6c119ecd46ceb32d77c3a1bec5f5e53505f01a0e1421531fffbaef7850d2064d`. IFC root postimage SHA-256: `95169c3ecfed0ba6cf45e29ffd1c911cf75819ef8d5b662cca0a4eed28a99e2a`.

## Wall type with extra property set

`🗑️generated/zcy-wall-extra-type` continues exact `zcx-wall-extra-set`: the rooted wall-type donor admits either the authoring set alone or the ordered authoring/extra-set pair. It checks the extra set's retained template link and both property-set rows, and retains that link alongside the actual wall type and optional layer-set/type pair in the source-indexed receipt. The existing paid layer cursor then continues for the same authored source. The supported extra shape remains the single guarded `Pset_WallCommon`; no relation or mounted graph is published.

The staged regression now drives a three-wall fixture through the extra set, wall type, layers, layer set, retained link and retirement; it was not run. All three staged Rust files parse without errors with the existing third-party Rust tree-sitter grammar, and the changed writer has no duplicate method names within its impls. Independent House source/capture checks verified rows #272–277 and their material references. No compiler or Cargo build was run.

Writer postimage SHA-256: `f5036d5abd0931628f94220e497a07f20a82ec2bc4ca3427c4807606f82d86fa`. The snapshot and IFC root are unchanged from zcx. Actual mounted export and eventual IFC relation emission remain unfinished.

## First slab type

`🗑️generated/zcz-slab-type` continues exact `zcy-wall-extra-type` after the source-ordered wall inventory. It reuses the paid layered-function builder and rooted donors for the first authored slab type, emitting its LayerFunctions property, authoring property set and IFC slab type while retaining the actual IDs in a source-bound cursor. It checks the source slab's empty extra-property-set condition under the same eight-entry root-map bound and resumable work used for walls; the completed wall inventory establishes the absence of an authoring template link. The carrier exposes this private continuation and the cursor retires with the original loan.

The staged regression covers denial and warm parity after a three-wall fixture, but was not run. All three staged Rust files parse without errors with the existing third-party Rust tree-sitter grammar, and a duplicate-method AST pass was clean. The pinned House source and historical rows #292–294 match; an independent GUID calculation matched `2mKYi9BYjALZ3vs0qquNGX` and `1IK2HQLYiW2t$2lariyHqM`. No compiler or Cargo build was run. Slab layers #295–298, later types, relationship emission and mounted exporter integration remain unfinished.

Writer postimage SHA-256: `d3b1c40c5e4e113af690d93c11d729dc28b8b319dd7738ddd3bb4be46f80cc5d`. Snapshot postimage SHA-256: `e999c42521282517eb18f8efd8913ca1e629f95f7331e4e9c3d8699ed61ddb4e`. IFC root postimage SHA-256: `4a420cde93dfae6a02123d7f0ea184b1a650db1d657d3f585d9d24c4849053f3`.

## First slab layers and set

`🗑️generated/zda-slab-layers` continues exact `zcz-slab-type` through the first slab's material layers and layer set. It shares the existing paid wall-layer traversal, donors and per-reference verification while using typed wall/slab predecessor checks; each slab material key resolves through the same issued, source-bound material receipts. The actual slab type/layer-set ID pair stays in the source-bound cursor for later relation emission and retires under the original loan. Carrier forwarding does not mount or publish the graph.

The staged Rust regression covers denial, warm row parity, retained pair and retirement; it was not run. All three staged Rust files parse without errors with the existing third-party Rust tree-sitter grammar, and a duplicate-method AST pass was clean. Independent House source/capture checks verified rows #295–298 and their issued material references #198, #138 and #114. No compiler or Cargo build was run. Later slab types, relationship emission and mounted exporter integration remain unfinished.

Writer postimage SHA-256: `2d9ddfbc33bb0b1208cad39312602a5317c3e6719ec7c373be69bfc9167dfe80`. Snapshot postimage SHA-256: `ae8b0254401960805c2b063b980bdf93a143ac13f8c8c122170d12bb20c878d3`. IFC root postimage SHA-256: `8950dea6a23bd0057916fd91b727468a9614f111218bf5751975993e34955850`.

## Indexed slab inventory

`🗑️generated/zdb-slab-inventory` continues exact `zda-slab-layers` with source-indexed slab phases and a paid inventory cursor. It retains each actual slab type and optional layer-set/type pair in source order, checks the preceding receipt before writing the next slab, and incrementally retires each completed temporary cursor under the original loan. The private carrier exposes the continuation; no product graph is mounted. The supported source shape still requires the bounded property map and no extra authored slab property sets.

The staged regression covers two source positions, skipped-index refusal, denied progress, warm row parity, retained pairs and retirement; it was not run. The three staged Rust files parse without errors with the existing third-party Rust tree-sitter grammar, and a duplicate-method AST pass was clean. An independent source-derived reconstruction matched captured IFC rows #292–312 for all three House slab types, including the requested second cohort #299–305. No compiler or Cargo build was run. Subsequent type families, relationship emission and mounted exporter integration remain unfinished.

Writer postimage SHA-256: `22902dc7b1059e49ed30b1ec32ff6666c35410856733ea7bd69f80bf8bd478ea`. Snapshot postimage SHA-256: `de571e214503a167d5ac922e6eb801f46e2da7f93d48035d549eb009dcf9ff4a`. IFC root postimage SHA-256: `3608e6e1efdf620625208b48cf92767ab1158edfd21c063ec0665d00cff771c2`.

## Indexed ceiling inventory

`🗑️generated/zdc-ceiling-inventory` continues exact `zdb-slab-inventory` through source-ordered ceiling types. It reuses the issued layered-function, rooted-row and material-layer owners for `IFCCOVERINGTYPE` with `.CEILING.`, retains each actual covering-type/layer-set pair in a source-indexed receipt, and incrementally retires temporary cursors under the original loan. The private carrier exposes the continuation. Its supported source shape requires the bounded property map and no extra authored ceiling property sets.

The staged regression covers two source positions, skipped-index refusal, denied progress, warm row parity, retained pairs and retirement; it was not run. The three staged Rust files parse without errors with the existing third-party Rust tree-sitter grammar, and trait/impl/struct duplicate-name AST checks were clean. An independent source-derived reconstruction matched captured IFC rows #313–323 for both House ceiling types. No compiler or Cargo build was run. Roof types begin at #324; relationship emission and mounted exporter integration remain unfinished.

Writer postimage SHA-256: `e87505c82d51db4322438ec86db15eb01b12ae565aab299d9633a3b54142d71e`. Snapshot postimage SHA-256: `c4ec0515a54d444a8cc11f7fcb1a5b9577736bfca2685146341ff0d3d98d053a`. IFC root postimage SHA-256: `5019f11f5087812ed06de44de47da03b9673af1484017fa050ad76acabf2b327`.


## Issued roof inventory, zdd

The private successor of zdc carries the original source through both authored roof types, paid indexed layer and material receipts, authoring sets, IFCROOFTYPE rows and layer-set associations. It refuses extra property sets and retires each completed cursor and its receipt collection through the original owner. The first roof follows the last completed ceiling; the second follows the first roof’s actual retained association. This is a private graph continuation and does not publish an export.

An independent reconstruction from the pinned House authored roof and materials data matched all sixteen historical rows #324–339, including GUIDs, material references and order. The staged Rust regression covers denied fuel, wrong indexed turn, warm row parity and existing controlled cleanup, but was not run. Tree-sitter parsed all three staged Rust files and a structural scan found no duplicate methods or fields. No Cargo build was run. The next historical family starts with column type #340.

Stage `🗑️generated/zdd-roof-inventory`; exact preimages and postimages are in its `updates.json`. Writer SHA-256 `08da2a1b2d6ebed6ef820d2087c14837474ce7fabfe341ecc62ed3ef161a9f27`, snapshot `1d73497b8121a98d176be148a9b2cc3d836fa623b6233e644a5227877e50360e`, export root `0dbdfd680fe17a08b1d67c944c2e6c1f4a0cc7d70df1a779a6baa9adbc5ee4e7`.


## Column family after zdd

The next authored type is `ct-chs-168`, name Steel Tube 168, Circle diameter 0.168, material `m-steel`, with no authored extra property sets. Historical rows #340–343 are respectively ProfileKind = IFCLABEL('Circle'), Diameter = IFCREAL(0.168), the two-reference Semio_Authoring set, and IFCCOLUMNTYPE with predefined COLUMN. Warm `ifc/🧬️data/🦀️.rs` uses `profile_rows` and `profiled_type`; its indexed map iteration precedes beam types. The material identity is #210, and historical #4173 associates that material with column type #343, beam type #350 and later steel products in ordered membership. Column and beam source identities and their references must remain in the material association owner until the later relationship turn.

The zdd paid layered donor accepts one LayerFunctions property and its type/layer-set association. It cannot represent the two typed property rows, a variable reference list, or the material-to-type association. A correct continuation needs a source-indexed profiled-type cursor with funded IFCLABEL/IFCREAL donor steps, ordered paid property ID storage, an authoring-set donor accepting the full stored list, and a material/type receipt joined to the original material identity. It must handle source changes and retirement at each partial turn; assuming #210 or #343 would break provenance. No source stage was produced because none of these pieces alone would publish the requested funded column family or preserve its later association. No build was run.


## Issued first column profile, zde

Private successor `🗑️generated/zde-column-profile` projects an indexed authored circular column from the original snapshot, advances the completed roof inventory, and uses the paid typed property donors to append ProfileKind and Diameter. The writer retains the two assigned IDs and retires the cursor and nested donors under the original job. It accepts only source index zero and Circle; source mismatches fail closed. These two rows correspond to historical House #340 and #341. The cursor does not yet emit the authoring set, type, or material/type relationship and does not publish an export.

Added Rust regression compares both rows with the ordinary writer and checks denied grant and skipped index; it was not run. Tree-sitter parsing and duplicate member checks passed; no Cargo or product writes. Exact predecessor and successor pins are in stage `updates.json`: writer `56d8b655a2a44020abb263b7be01cad66d681557f6dd4af49b6704ef4b9fbe0b`, snapshot `9b4fe4b9fa821a4c4cfa90fe642e3a785dd0b35ba8c3704018b416f8cdd31cf8`, carrier `81a1a0ead7247e4c5205d9b43bb2ea60a853324375d253b2d753bed9eda7afdf`.


## Issued first column type, zdf

Private successor `🗑️generated/zdf-column-type` extends zde through the two-reference authoring set and IFC4 column type. It guards against extra authored sets, resolves the authored material by one funded indexed source turn per candidate against completed material receipts, and retains the actual material and type IDs together in the original cursor for a later association. Missing materials, non-circular profiles and other indices are refused; no relationship is emitted. Nested keys and donors retire with the original writer.

The independently computed GUIDs match historical House rows #342 and #343, including ordered property references and COLUMN enumeration. The Rust fixture now checks denied work, paid source identity and row parity against the warm writer, but was not run. Tree-sitter parsing and duplicate member checks passed; no Cargo or product writes. `updates.json` holds guarded preimages; post hashes are writer `c7686801f5539d98ee61f4f48dff9681e0b8d063e2b0dcd81bfe95931ccecf78`, snapshot `d326e0fa06c13b1ff32ddda413f706d6f035ab510d10f77cddf8b16bd9aaf93e`, carrier `e29e48e09f7cf8b5fab3f3f92ce884470fdd92adbf333abdd41ec6d3f2ac8aea`.


## Issued first beam profile, zdg

The next House family after the sole column is the I-shaped beam. Private `🗑️generated/zdg-beam-profile` extends the source-bound cursor through its five ordered paid property rows #344–348, using the column type receipt as predecessor. It requires exactly one preceding column and the first authored IShape beam, and retains each assigned ID and nested donor under controlled retirement. The beam set, type and material association are not emitted.

Independent reconstruction from the pinned authored I-shape matched all five historical property rows. A Rust parity/denial/index regression was added but not run. Tree-sitter parsing and duplicate member checks pass; no Cargo or product writes. Exact predecessor pins are in `updates.json`; post hashes: writer `a20ac603e696695ad8f38d07f7271f52f75fc481b02e4cd4fc653d0e27696778`, snapshot `7b67bbb8a95e410477d4a6caeaf8d849fee6569422464a70cfea2aaabd1205fe`, carrier `924571328682372af19cdbda25b08445a8921030749874132aa6b766549f1f0f`.


## Issued first beam type, zdh

Private `🗑️generated/zdh-beam-type` adds the five-reference authoring set and IFCBEAMTYPE to zdg, guarded by authored extra-set absence and an indexed paid lookup of the material receipt. The beam and column cursors retain their own source-bound material/type pairs in warm family order; for House both resolve to the steel receipt, and the column precedes the beam. A later relationship cursor still needs to consume those pairs together with product members; no relationship is emitted here. The donor and keys remain under controlled original-writer retirement.

Independent GUID computation matches historical rows #349 and #350. Extended warm-row parity, denied grant and retained material pair regression is staged but unrun. Tree-sitter parsing and duplicate member checks pass; no Cargo or product writes. Exact guarded hashes are in `updates.json`; post writer `ab9e3b37d869390da2a1a1440d3eb26913a14fa5283996aab34f3b9e35bd1390`, snapshot `755852906a371b2fc2481e5de20c0bf8488be0d69f160e793049ba0216d05c56`, carrier `3407f4534d753ec34c50bcf2ff5d5b642a8d7d1073a4f5863d9b9473bb095ed3`.


## Issued first window dimensions, zdi

The next family after the House beam is the window inventory. Private `🗑️generated/zdi-window-dimensions` advances the first source-indexed window through its first five paid real property rows #351–355, after the completed beam type; it requires exactly one preceding beam, refuses other window indices, retains the actual ordered row IDs and retires the cursor/donors with the original writer. The integer Panes row #356, material labels, optional values, set, type and later windows remain.

Independent reconstruction from the pinned authored Bay Window matched all five historical rows. Added denied/skipped-index and warm-row regression is unrun. Tree-sitter parsing and duplicate member checks pass; no Cargo or product writes. Exact guarded hashes are in `updates.json`; post writer `98b8b6f3a4970a1b212ccf907ac4ea72feadd2af260ece2aa7d113b63b29861b`, snapshot `7f855b1ff884e619c71b93a344fdba4512b4390b2767cbb69da67f7acef3da32`, carrier `f98d8d4ae2292a1d2cd2101cd9fc7433dd8b87888920e7459fe0295a36b4326e`.


## Issued first window type, zdj

Private successor `🗑️generated/zdj-window-type` advances first authored window through rows #356–363: paid Panes integer, material key/name labels with a funded source-indexed lookup, three optional real values, eleven-reference authoring set and IFCWINDOWTYPE. The cursor requires all three optional values, an existing source material, no extra property sets and first window index; other inputs fail closed. It retains actual row/set/type IDs and retires nested donors in the original writer. The remaining four House window types are not emitted.

Independent GUID computation matches historical #362/#363, including the House triple-panel partition; the previously checked first five property rows match historical #351–355. The extended Rust warm writer parity, fuel denial and retirement regression is staged but unrun. Tree-sitter parsing and duplicate member checks pass; no Cargo or product writes. Exact guarded hashes are in `updates.json`; post writer `b88e7df58035d3870e926605218a9d0f181f7856705b3785e85f9e7481b46abe`, snapshot `8b58fa1234bcca8e50c388a21e7ea0603cc20d97980b870fc739923f3cf68981`, carrier `1eeca77bdc601a155332c5b229c52df805767d6a8c55b8ecab4471fc6eac60a8`.


## Issued source-ordered window inventory, zdk

Private `🗑️generated/zdk-window-inventory` advances the existing paid window producer through the authored source inventory, retaining source-indexed type IDs and retiring each window’s nested details and dimension donors before starting the next. The first property uses the retained beam type as predecessor; each later window uses the actual preceding window type receipt. Indexed source access is charged. The current supported shape still requires all three optional thermal values and an existing material; missing values or extra property sets fail closed rather than changing output.

A two-window Bay/Casement warm parity, denied grant and retirement regression is staged but unrun. Independently computed Casement GUIDs match historical #375/#376. Tree-sitter parsing and duplicate member checks pass. No Cargo or product writes. Exact guarded hashes are in `updates.json`; post writer `54c92683a7bf5553609270f04c8451daadf4669e42e8824d8a25f7167132a927`, snapshot `c00c2179132304e896369c24980d32b5db92af1abf53b2c6d25f927a974405fa`, carrier `51a5d7a7898e3d36ba0ec85d2bc5ef6bb3cf470ca2a9d742122ffbcc57bf5f22`.


## Issued first door dimensions, zdl

The exact pinned IFC capture SHA-256 `086009f7b431d1599100a2f9360da21428ac8a69122a747503e6777c07043195` has five 13-row window groups #351–415, ordered Bay, Casement, Cellar, Picture, Small. Each group has UValue, GValue and FrameFraction and an eleven-reference set; the Cellar window alone uses DOUBLE_PANEL_VERTICAL. The first door starts at #416, after Small Window #415.

Private `🗑️generated/zdl-door-dimensions` advances the first source-indexed door through four paid real properties #416–419, binding the actual last completed window receipt as predecessor. It refuses other door indices and retains four row IDs and nested donors until controlled retirement. Leaves, Swing, material, optional UValue, set and type are not emitted. The staged warm parity/denial regression is unrun. Tree-sitter parsing and duplicate member checks pass; no Cargo or product writes. Exact guarded hashes are in `updates.json`; post writer `1d0ab13a55c3583d2894d795445582ec058956204ca96f85359c7eeb048ec3db`, snapshot `af8efdc73c53cf1f95919435516d3fb5d8d26e990399112b24feab09c8a7c4b2`, carrier `8fd7acd886d7b5ed23af6c07b8be9dc9dcb3e51101d9d0daa40a7c19e9d1a785`.


## Issued first door type, zdm

Private `🗑️generated/zdm-door-type` completes first source-bound door rows #420–425 with paid Leaves, Swing, material and UValue donors; the eight-reference authoring set and IFC4 door type retain actual predecessor IDs. Leaves and swing map to the warm operation literals, including both double-door swing cases. The source must have UValue and no extra authored property sets; other door indices remain unsupported. All partial donors and keys retire with the original writer.

Independent GUID computation matches historical first Cellar Door #424/#425. The staged warm writer parity, denied grant and retirement regression was not run. Tree-sitter parsing and duplicate member checks pass; no Cargo or product writes. Exact guarded hashes are in `updates.json`; post writer `e2800b26ae836b38308c9fbb24fe15e6827893f676888e67ec6432d82b4cff10`, snapshot `aa859f295a1c87750c8c1b0df0d737dc316dc2d9f50637bd0023c761c25d6db6`, carrier `e2db4c0c41c49ab64175945606b8f1db509b2d19992ab0f954b7e404fe0f272c`.


## Issued source-ordered door inventory, zdn

Private `🗑️generated/zdn-door-inventory` advances the existing paid door producer through source order, retaining the actual type ID for each door, using the prior type as the next predecessor, and controlled-retiring both per-door cursors before advancing. Indexed source access is charged. The supported shape requires an authored UValue and no extra property sets; missing values fail closed.

The exact historical capture has five ten-row door groups #416–465 with UValue present and ordered eight-reference sets, including left, right and double door operations. The next row #466 is IFCPROJECT; warm `ifc/🏛️spatial/🦀️.rs::emit_with_levels` constructs it from authored project name, description, semicolon-joined phases and issued context/unit references, then records it in element links. The paid inventory does not yet emit that project.

A two-door warm parity, denied grant and retirement regression is staged but unrun. Independently computed Front Door GUIDs match historical #434/#435. Tree-sitter parsing and duplicate member checks pass; no Cargo or product writes. Exact guarded hashes are in `updates.json`; post writer `7637b103fa9d86772bf45c0f0432e5b370f321a2544d60e13040e2958f988d52`, snapshot `57f7b63be493a79dcb9c2c01c7c98be3a179346cd2e9a60d9b9d778202dc16e4`, carrier `c2e13768b897313958480b8093365921f64a9d9278b432a6dd98c06ac04761bb`.


## Issued spatial project, zdo

Private `🗑️generated/zdo-spatial-project` advances terminal door receipts to an issued IFCPROJECT with the actual retained context and units, authored name and description, and incrementally funded semicolon-joined authored phase names. The donor keeps its assigned row ID and retires under the original job. It accepts at least one completed door and bounded source strings and phase count. The later warm element-link mapping and site graph are not yet emitted.

The independently computed project GUID matches historical #466; a staged warm writer parity, denied grant and retirement regression was not run. Tree-sitter parsing and duplicate member checks pass; no Cargo or product writes. Exact guarded hashes are in `updates.json`; post writer `beebe9d0c7ed2d387ed53357fbbd64f4af1c2564ec4e21c7de979e9db65970a9`, snapshot `ed2c94ae3b15f2a190dd287876dcf00037a46a57f67ba6508e0916e44688156e`, carrier `9b2058c5a99a164e94072817f7ccb486d56bff67e3f1203889f10e52df6eabac`.


## Issued site placement, zdp

Private `🗑️generated/zdp-site-placement` retains the issued project ID in a private typed project link, binds the first authored site key to the same snapshot, and emits paid IFCLOCALPLACEMENT #467 using the actual issued origin axis. The donor, project link and original source loan have controlled retirement. This link is not yet a populated general element map. The site boundary points #468–471, polyline, shape and IFCSITE #475 remain unimplemented; no site row or external export is published.

The exact historical capture confirms #467 and the subsequent site row order. The staged warm writer parity, denied grant, wrong site index and retirement regression is unrun. Tree-sitter parsing and duplicate member checks pass; no Cargo or product writes. Exact guarded hashes are in `updates.json`; post writer `28c2b72f45fc175a16f7d3b238b3915ba8ded284c48248004b93e5fdc79638e2`, snapshot `b5876b0f717723b0fc62b510d1bda5ebaef1eb43bdedd0ff0838705bdb6b3c2b`, carrier `0802c901fa1a39177e2bf2804ec09175db202c3d963d61d123f0334eb733924f`.


## Issued site boundary, zdq

Private `🗑️generated/zdq-site-boundary` projects the first site’s indexed authored boundary, funds 2D Cartesian payloads and uses the existing writer point deduplication to retain each actual point ID in source order. It then admits a closed IFCPOLYLINE using those IDs and the first ID again, guarding graph continuity and retiring all nested donors with the original loan. Site boundaries with fewer than three or more than 256 points fail closed. Footprint shape and IFCSITE are not emitted.

The exact pinned capture confirms House rows #468–472 and the warm `loop_curve` closure rule. The staged warm point/polyline parity, denied grant and retirement regression was not run. Tree-sitter parsing and duplicate member checks pass; no Cargo or product writes. Exact guarded hashes are in `updates.json`; post writer `e76ac591252e6f6381ab2936fa0a35efdd9a178afaf16193d4a63c346d04571c`, snapshot `1f07cf9caabfd5fe15e3ccc490f5f22a62097671e57ee5316c1dc25dc12ea010`, carrier `499653821d9fdaa6f842f225cb882f48b8fbdebdfec8aab6a630b85690027d5e`.


## Issued site footprint, zdr

Private `🗑️generated/zdr-site-footprint` adds paid FootPrint/Curve2D representation #473 and product definition #474 after the retained boundary polyline. It binds the actual issued footprint context and ordered predecessor IDs, validates the completed nested payload and retires donors with the boundary owner. IFCSITE #475 and its links are not emitted. Its warm source is `ifc/🏛️spatial/🦀️.rs::emit_with_levels`; latitude and longitude use `compound_angle`, a four-integer conversion in that spatial owner, and elevation uses the shared real conversion. A site donor needs a shared no-allocation geographic parts helper and paid integer lists, actual site identity/name, placement and definition before it can emit that row.

The exact pinned capture confirms #473–475. The staged warm footprint parity and denied grant regression is unrun. Tree-sitter parsing and duplicate member checks pass; no Cargo or product writes. Exact guarded hashes are in `updates.json`; post writer `3b374d785389551693ed71dd526f0182cfc509cbbaddb948ed63b0590aeaebec`, carrier `f031600e7cc193aedb65b2a826324e60b81df6d399c1d2326dc9f127be62d3fe`. Snapshot remains at zdq.


## Issued IFC site, zds

Private `🗑️generated/zds-ifc-site` adds the first authored IFCSITE #475 after the paid placement and footprint. It retains the assigned site ID inside the boundary owner, copies the source name/key under retained grants, uses actual placement/definition IDs, funds both four-integer compound-angle lists and the elevation decimal, and retires all nested allocations with the source owner. The supported site still requires the first site with a 3–256 point footprint; no spatial aggregation or later building is emitted.

The warm spatial exporter now calls the same allocation-free signed compound-angle parts function as the issued donor, preserving its arithmetic and edge handling. Independent vectors for 46.948 and 7.4474 reproduce historical `(46,56,52,800000)` and `(7,26,50,640000)` and the computed GUID matches historical #475. A staged warm-row/denial regression is unrun. Tree-sitter parsing and duplicate member checks pass for all four sources; no Cargo or product writes. Exact guarded hashes are in `updates.json`; post writer `8b09cffe8e4502a6e0c53181d80f5364a2c93508ef2d1f1769b8436925b7d1a7`, snapshot `7b39ff82b876bbdb4d5d98c9eeb363c2e9d35ab138aed65dd8bcbc6773b19527`, carrier `4b0f7a6ec4890710c97a2b4e19f26d932217acffe6990cd4687f1906c7cc732d`, spatial `c34fb2ab29659ebb130a2e43d498c25cf5b0b548e17160ae5424b759f10b19ec`.


## Issued building placement, zdt

Private `🗑️generated/zdt-building-placement` binds the first authored building and its site key to the issued first site, then funds the 3D point, axis and site-relative local placement (#476–478 in the pinned House). Point IDs use the existing paid writer dedup; the original origin axis is reused if the point resolves to the retained origin. Rotation requiring a direction is explicitly refused using the same warm `abs() > 1e-12` condition. Other building indices and non-origin pre-existing axis reuse remain unsupported. The next IFCBUILDING #479 is not emitted.

The exact capture confirms House point `(6,9,0.3)`, axis and parent placement. A staged warm-row/denial regression is unrun. Tree-sitter parsing and duplicate member checks pass; no Cargo or product writes. Exact guarded hashes are in `updates.json`; post writer `d4ddac1dea9bd924afd552badb414f489ce2bb8c0e00bcb06ddd748c40185fe0`, snapshot `944472e9b179767959e985ab18a53e0bc9556acd5c7fbf4a4e32b1d4a7f4a502`, carrier `f3e96636af000bbb1f7aa7438982cc21a2ab8c51ce97ae63e3451c28cb88f721`. The shared warm geographic helper from zds remains required.


## Issued building datum proof, zdu

The warm building datum is not generally interchangeable with the site/building sum: the first source-ordered matching storey uses `(absolute_elevation - elevation)`. Private `🗑️generated/zdu-building-datum-proof` adds a paid indexed scan for that first authored storey and retains the exact scalar only after `OriginalStoreyLevels::get_in_scope` validates the same source, operation, generation and parent. A missing published level remains pending. With no matching authored storey, only an exhaustive scan admits the warm fallback sum. The exact levels accessor preimage used for this design is `zgk-house-bcf-building-placement-and-slab-containment-inputs` original-storeys SHA-256 `a3d54fda5c6b425e872f5ab2cbefb9423bc4a71c281e4ecb777c856b12569cb1`.

The historical first House storey is Attic #483 at relative elevation 5.5, so a plain unproven sum would skip the warm operation order. The proof remains private in the carrier; there is not yet a source-sealed transfer into the separate writer crate, so IFCBUILDING #479 is not emitted. Root source parses with the third-party Rust grammar; no Cargo or executable regression was run. Exact guarded hashes are in `updates.json`; post carrier `ab753ea2b54693ad50efcde16e4fff193ce5d6b568e79eb4da3384bd0658f4d6`.


## Issued building entity with source-funded datum, zdv

Private `🗑️generated/zdv-building-entity` is an alternative successor of zdt: rather than transfer zdu’s private scalar across a crate cycle, the writer computes the equivalent datum under its original source loan. A bounded indexed scanner selects the first source-ordered storey for the issued building, reconstructs the same sign-group and `(level, source-key)` stacking order as the original storey owner one funded candidate at a time, and performs the exact `(building_elevation + site_elevation + storey_elevation) - storey_elevation` operation. The no-storey fallback occurs only after a complete source scan. It then funds and emits IFCBUILDING #479 with actual name/key, placement and retained datum; building ID and all donors remain in original custody. Input counts over 4096 fail closed.

Four language-neutral vectors are in `ifc-building-datum-vectors.json`; an independent sorted-reference versus incremental-scan check passed 5000 seeded cases including duplicate levels and negative stacks. This compares algorithm models, not the staged Rust. The pinned House #479 GUID matches, tree-sitter parsing and duplicate member checks pass, and the staged warm/denial regression is unrun. No Cargo or product writes. Exact guarded hashes are in `updates.json`; post writer `3fc3980ce03d285fb81f16a3624c66cd46b4cd05d972e536c280c1b93edd44d3`, snapshot `ca2f2e6af5d85222bcb901406f8c0b608b28303b4b94a80ef2857f69c37f0d85`, carrier `53d064e82a9195a46bc2bb0eb61ae93ea547d7856d19af25e7c80c8e204e611f`. The zds warm geographic helper remains required; no zdu scalar handoff is used.


## Issued first storey, zgo

Private `🗑️generated/zgo-first-storey` extends the combined zgl writer with the actual first source-ordered storey selected by the paid building datum scan. It retains that relative elevation, funds the 3D point, axis and building-relative placement, then the IFCBUILDINGSTOREY row; original or building axis is reused when its point is shared. The historical House Attic is #480–483, with elevation 5.5 and GUID `1$yEXQhgYH3r89JP340HN4`. Other storeys and relationship links remain.

The new row guard uses `Part21F64Decimal::matches_decimal` from the separate zgn contract stage, so the zgl-based writer delta must be composed with zgn’s contract and disjoint building guard. Staged warm parity/denial regression is unrun; tree-sitter syntax and duplicate member checks pass. No Cargo or product writes. Exact guarded hashes are in `updates.json` SHA-256 `b702227d7997419a91900b241b432a2c1d4dc0b4fcc918d81826f833cfa18433`; post writer `25e201f5df6521e559223d055eed54229c65fa5f99e72839d81b0c19b81b0893`, snapshot `318a45a924e76a2ae2021a26ebdb2a8fec18c002f5b75d16912a1974a5359cc6`, carrier `e7d927c0efe6993e6c1fc4bcb977203ad55010452c4669dfbc5853061ebf20c4`.


## Issued source-ordered storey inventory, zgp

Private `🗑️generated/zgp-storey-inventory` extends the combined zgo writer through the authored first-building storey inventory. Each source ordinal gets a targeted funded stacking calculation, paid point/axis/local/entity rows and a retained source-indexed receipt. The previous storey ID guards order; original, building and prior-storey axes can be reused by actual point ID, including House Ground Floor’s origin reuse. Each completed per-storey cursor retires before the next, and all receipt storage retires with the owner. Storeys of other buildings and source counts over 4096 fail closed.

The historical capture has Attic, Basement, Ground Floor and Upper Floor #480–493; independent source-order stacking reproduces relative elevations 5.5, -2.6, 0 and 2.8. The staged four-storey warm parity/denial regression is unrun. Tree-sitter parsing and duplicate member checks pass; no Cargo or product writes. Exact guarded hashes are in `updates.json` SHA-256 `f88a4f4f87ada8010dd496aac1eebd9421e19eec6d0ca2b6fe7218b9f73d37a4`; post writer `3b2584dca36cf5e00e4f9b0894a185df67cb7db9c1bebd1125dd28e9a73ee04a`, carrier `78e7cd3f873681f8875d2f869dc2088756b2159acccd28c5ef6bb3cf470ca2a9d742122ffbcc57bf5f22`. Snapshot remains at zgo. The old first-only entry is replaced by the indexed turn and inventory driver.
