# CAD raw duplicate APFS extent audit at 17:46 UTC, December 29

The host reported 16,172,163,072 bytes free at 17:45:42 UTC. No additional candidate with useful host-space recovery was verified in the bounded private CAD scratch inventory. Three generated work files each charge 340,934,656 bytes (about 325 MiB). Each is byte-identical to the adjacent module runtime and shares all physical data with it.

| Instance beneath `/Users/ueli/.sbc` | Generated work inode | Retained module inode | SHA-256 | Shared file bytes |
| --- | ---: | ---: | --- | ---: |
| `i/d28-ui` | 458529209 | 458529268 | `f55fec47c591c9fbd797a1618a8b1992c9334073c1d70254196127739f199388` | 340,933,536 |
| `i/rc5` | 442060409 | 442060417 | `f55fec47c591c9fbd797a1618a8b1992c9334073c1d70254196127739f199388` | 340,933,536 |
| `rc5/.cache/b/p/m/browser/prototype/instances/boot-live/cad` | 439547436 | 439547488 | `c7de124281239226de4febb9ae0bb90f5de628f3225ee058888cd72ceff166c5` | 340,933,324 |

The exact generated path beneath each instance is `work/cad/transpiled/semio_hub_cad_component.core.wasm`. The adjacent installed module path is `modules/📐️cad/semio_hub_cad_component.core.wasm`. The targeted open-file scans found no holder for any of the six paths. macOS `F_LOG2PHYS_EXT` mapped equal device positions over the full length of each pair, in 340, 340 and 136 intervals respectively. Separate inodes and single link counts therefore do not imply separate data blocks. Removing the generated files would leave those blocks held by the module copies.

Retain the module copies, private instances and qualified Pages and diagnostic evidence. The first core identity is documented in [CAD Pages release](cad-pages-release.md), and the last in the [qualified release 9bd4062ddf58 browser audit](cad-rc10-expanded-search-actions-dec27.md). The retired 705 MiB named scratch is recorded separately in [named core custody](cad-named-raw-custody-dec29.md). The current `repo cache status --area=implementation --json` shows owner `sealed` and an old recorded sample with zero entries. It does not expose a live retirement plan. The [sealed owner audit](sealed-implementation-preview-audit.md) documents why repo's generic collector has no sealed-owner delegation and why the internal owner collector is unsuitable as a read-only preview. No files or cache state were changed by this audit.

Receipts `20261229T174459708Z-79878-09ylgl`, `20261229T174518627Z-94478-psnnma`, `20261229T174526449Z-99441-tqrn2j`, `20261229T174542422Z-12062-hxx3hh`, and `20261229T174559625Z-23908-vhd4ab`.
