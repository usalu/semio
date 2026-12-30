# Additional historical CAD staging duplicates

The read-only audit found two disposable generated raw stages. Each has a preserved packed counterpart with the same application payloads.

| Raw generated stage | Retained packed stage | Release | Raw allocated bytes | Reconstructed raw core SHA-256 |
| --- | --- | --- | ---: | --- |
| `/Users/ueli/.sbc/nnum-dec26` | `/Users/ueli/.sbc/wqual-dec26` | `6114674d896f` | 402,518,016 | `eaa067e4bc69ead9acb13ec05660f875af5cd4598973805f324c8e4bc1f2cc02` |
| `/Users/ueli/.sbc/rc11-raw` | `/Users/ueli/.sbc/rc13-qual` | `9069a1f237f0` | 404,881,408 | `f55fec47c591c9fbd797a1618a8b1992c9334073c1d70254196127739f199388` |

For each pair the 1,516-file raw tree had 1,474 SHA-256-identical files at the corresponding packed paths. The omitted Wasm was reconstructed by streaming the retained gzip shards, independently verifying its byte count and SHA-256. Every changed JavaScript and CSS file was byte-identical after reversing the common static-site loader prefix and release URL rewriting. The remaining HTML changes were the publisher's metadata additions, entry-module swap for `semio-boot.js`, and release prefixes. The only omitted auxiliary file is the 26-byte `{"owner":"boot-live:cad"}` generated ownership marker. [Core reconstruction](/Users/ueli/Documents/semio/.cache/f/runs/20261229T111031232Z-22777-2g7fp4/output.log) · [File comparison](/Users/ueli/Documents/semio/.cache/f/runs/20261229T111148023Z-26505-0aswhp/output.log) · [Publication transform verification](/Users/ueli/Documents/semio/.cache/f/runs/20261229T111221833Z-28049-kq73yt/output.log)

The prior exclusion was valid for `rc11-qual`, whose core differs. The verified comparator for `rc11-raw` is the separately retained `rc13-qual` release. The latest private diagnostic `d28-local-ui-qual` independently reconstructs the same core and remains protected.

The macOS open-file census returned no handles or working directories in either raw stage at 11:11:26 UTC. Recheck holders, directory identities and packed counterparts before deleting either stage. The nominal sum is 807,399,424 allocated bytes. APFS clones can make the actual reclaimed device space smaller. Preserve both packed copies, the support instances, the real Pages checkout and the older `site-v15` update-acceptance fixture. No deletion was performed. [Open-file census](/Users/ueli/Documents/semio/.cache/f/runs/20261229T111126537Z-25647-qluhxh/output.log)
