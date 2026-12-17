# Workbook edit leaf peer fold

Folded the snapshot `g1-m06/1797046781608-000000-g1-server.json` and all later relevant journal segments through captured origin heads; 19 heads were unchanged on recheck, seven post-snapshot segments were read, and no read errors occurred. The five existing candidate bases all matched the local bytes during this check.

Three of those bases differ from the folded peer:

| Path | Local base SHA-256 | Peer SHA-256 |
| --- | --- | --- |
| Base editor root | `c3f5ad226d0dc1a494df788ec00e1141d80b1902fdd5513388e4ea63809e1f4b` | `d0abbb3db7fe0f315892be2cea489512c5bb4f474ab70ad567fd680291de3287` |
| Base Cargo manifest | `e15983804ae0dd8df2a6ea5c13d68eec8c054a57d9e8480541c56613356e0d9d` | `bb2265cdc32907ed98d7c427049f7e1844c4165164954181dde128de81ff8f36` |
| XLSX workspace Cargo manifest | `6adcedc62e1b94ddd766e01d1e80b3b054979ab9fa96bab808a30761c015e40d` | `9c6f2d6d529abfd661d0d7d4dd5f3d186c7d67eb5df6df5baeb685ab8228371d` |

Edit-rules and workbook.rs match their candidate bases. The two new leaf paths have no folded peer entry. Differing peer blobs were checked for both digest and recorded length and preserved by digest under `🗑️generated/workbook-edit-owner/peer/`.

Peer workspace retains snapshot-model membership and workspace dependency, absent locally. Local adds destination-work, worksheet-root, number-format, viewport-index and several numeric/cell diff workspace members. The peer base manifest lacks local number-format and direct-work dependencies. The peer editor root predates local shared-string source and number-format changes, locale-aware clipboard calls, and bounded edit execution contract. These differences require closure-aware reconciliation; the folded blobs are not permission to overwrite either side. The coordinator can advance after the captured heads. No live source or Store changes were made.
