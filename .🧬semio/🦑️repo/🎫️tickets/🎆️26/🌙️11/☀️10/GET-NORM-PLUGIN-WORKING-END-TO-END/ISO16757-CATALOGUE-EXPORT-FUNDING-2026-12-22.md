# ISO 16757: funding of the whole-catalogue IFC export

Paths are relative to `✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any`. n = classes + series + definitions + products + documents, p = products, d = property definitions.

## What the batch job allocates without paying

`IfcExportJob` (`🧬️schema/💡️inferences/⚖️checks/🧰️check-builders/🧩️parts/🏛️ifc`) cannot run as an interactive job because nothing below is quoted or charged:

| Owner | Allocation | Size |
|---|---|---|
| `IfcCatalogueIndex` | five `BTreeMap<String, usize>` | n nodes and n copied identifiers (up to 1,020 bytes each) |
| `Part21Builder` / `Part21Document` | one value tree per record, every text copied | grows with the file, several times its size |
| `CatalogueProperties` | `BTreeMap<String, u64>` of dictionary references | up to d copied identifiers |
| `ProductPropertyCursor` | per product one map, one set and one list; kept until the job ends | all property identifiers, copied twice |
| `groups`, `definitions`, `ReferenceCursor` | membership and declaration lists as numbers and again as values | classes + 2p numbers, then the same as values |
| `pending_output`, `output` | the whole file as 4,096-byte strings, before the host pages | file size |

Paying for these would need a quote and a receipt for every tree node and string, and a paid return of each. That is not worth doing: the paged exports (gbXML in `bim`) avoid the owners instead.

## What the mounted export pays for

It follows the gbXML pattern: the text is read from the borrowed snapshot, only ordinals and entity numbers are kept.

| Owner | Rows | Paid through | Notes |
|---|---|---|---|
| Orders of classes, series, definitions, products, documents | one `usize` per row | `InferenceValues<usize>` | nothing is allocated for a list already in identifier order |
| Orders of members (class, product) and dictionary identifiers | p and d `usize` | `InferenceValues<usize>` | built after the checks passed; same shortcut |
| Second buffer while sorting | one list at a time | `InferenceValues<usize>` | merge sort; the previous pass is returned, paid, before the next one starts |
| Entity numbers of products | p `u64` | `InferenceValues<u64>` | written once, when the product record is written |
| Entity numbers of dictionary references | d `u64` | `InferenceValues<u64>` | written once, at the first use of an identifier |
| Page | 4,096 bytes, one at a time | capacity receipt | moves into the host queue through `push_original` |
| File name and MIME type | 30 bytes | capacity receipt | |
| Source loans | one per value list | `admit_source_step` | returned by `close_step` |

Avoided entirely: identifier copies, value trees, property maps, reference lists, the file as strings. The position (`IfcCatalogueWalk`) is a `Copy` value.

Computing time instead of memory:

- Sorting: O(n log n) comparisons, one paid operation each.
- The properties of one product are read in identifier order by scanning: O(q²) comparisons for q properties of a product. The list of property references walks them a second time.
- At most 512 small actions per paid operation and 64 paid operations per turn; the turn ends earlier when the host asks for it.

Limits: 33,554,432 bytes per file (`ArtifactOutputChunks::MAXIMUM_TOTAL_BYTES`), the text limits of the batch export, and the same checks in the same order. Every refusal has a code with English and German text.
