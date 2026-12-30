# IFCZIP public status localization

The current [ZIP reader](/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/ifc-zip.ts) raises `IfcZipError` using English message text; [app.ts](/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/app.ts):574–576,1544–1548 localizes the prefix but appends that text verbatim. Thus German users receive English reasons. Twenty-seven distinct literal reasons are affected; `size_limit` can arise on either intake or output, `output_name` and `source_size` are output-only, and the other 24 are intake-only. In addition, the intake wrapper turns unexpected host/decompression exceptions into `IfcZipError` with arbitrary original text; unexpected writer exceptions currently reach the generic error status. Cancellation is a separate path.

| Proposed stable reason | Current English detail |
| --- | --- |
| `filename_invalid` | filename is invalid |
| `filename_bom` | filename starts with U+FEFF |
| `record_boundary` | record boundary is invalid |
| `extra_incomplete` | has an incomplete extra field |
| `extra_unsupported` | requires unsupported ZIP64 or extra data |
| `unicode_ambiguous` | has an ambiguous or incomplete Unicode path |
| `root_required` | must contain a root .ifc file |
| `footer_ambiguous` | has ambiguous directory footers |
| `single_model` | must contain one model on one disk |
| `directory_boundary` | directory boundary is invalid |
| `root_member` | must have one regular root member |
| `regular_file` | does not contain a regular file |
| `compression_flags` | uses unsupported compression or flags |
| `member_directory` | member directory is invalid |
| `size_limit` | exceeds the model size limit |
| `headers_mismatch` | local and directory headers disagree |
| `member_overlap` | member overlaps the directory |
| `names_mismatch` | names in local and directory headers disagree |
| `unicode_mismatch` | Unicode paths in local and directory headers disagree |
| `metadata_mismatch` | local sizes or checksum disagree |
| `descriptor_invalid` | streamed member descriptor is invalid |
| `descriptor_mismatch` | streamed member descriptor disagrees |
| `unexpected_trailer` | has unexpected bytes before its directory |
| `declared_size` | model exceeds its declared size |
| `payload_mismatch` | model size or checksum changed |
| `output_name` | requires a root .ifc filename |
| `source_size` | source byte length changed |

The inspected IFCZIP owner has only an empty `IfcZipError extends Error` with no reason member; the shared ZIP writer surface exports byte/metadata helpers, not a relevant reason enum (`20261228T150410242Z-98667-073lop`, `20261228T150414973Z-98940-i21aci`). Reusing the existing error class with a new closed typed reason and explicit English/German dictionaries avoids using translated or prose strings as logic.

The ticket-only [public-status JSDOM case](ifc-zip-status-localization-red.ts) actually opened the authored U+FEFF ZIP in German and failed on the mixed-language status `IFCZIP konnte nicht geöffnet werden · filename starts with U+FEFF` (`20261228T150442006Z-291-va6p8d`). This is simulated DOM, not browser execution.

[Hash-fenced in-memory overlay](ifc-zip-localization-overlay.mjs) and [reason table](ifc-zip-localization-reasons.json) propose a typed error code and preserve all current 27 English details. German details are separate from prose matching. Unrecognized exceptions in named ZIP signature probing, decompression or archive writing become a bounded generic ZIP reason; abort identity is retained. Non-ZIP probe errors keep their existing route. ZIP preimage `0e4019bcfab92c866f5ae1e70f72483b1086e666846cb7fde158bfe38cf87ca1`; app preimage `e214efdb58b091b9c549ee46c43c1c8795ce49fe0025de9e72f3e7b5d0f76d32`; reason table SHA `2ef3840d5142b3da33751cdff22566163aa1779fb3eb51f77fcf0157ed60c052`. The transform refuses any different preimage; after the Description overlay changes app.ts, the owner must explicitly authenticate and rebase this fence. App touchpoints are the ZIP import, a separate typed German table after `type Label`, and the `IfcZipError` status branch.

Latest transformed ZIP/app SHA-256 `1e38df6a7b56afa6e7464173fc1b94a845e1e7b4a01a58d3c803303039fc69f9` / `d6a54937db357ca292bef1080319bd1cac2d5b8be7810184830b679da1514e2f`; syntax-only transpilation passed `20261228T150850093Z-12086-shva5p`. The same public JSDOM case passed on the in-memory overlay `20261228T150902395Z-12605-b4zcev`. [In-memory domain proof](ifc-zip-localization-overlay-proof.ts) confirmed known English detail, bounded unknown ZIP sniff/decompression/write failures, and exact cancellation reason `20261228T150840618Z-11692-z5t1cs`. Strict type checking, complete fixture tests and real browser acceptance remain. No production source, Pages, or shared harness was edited.
