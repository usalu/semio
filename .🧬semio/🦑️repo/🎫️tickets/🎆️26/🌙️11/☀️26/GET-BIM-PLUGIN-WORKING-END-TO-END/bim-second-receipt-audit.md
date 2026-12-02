# BIM Second Published Receipt Audit

At inspection, published module receipt wasm SHA-256 `da6266e818314bb03080b19df58decda89eae48a40088b2e5fdecc5cdb174394`, source digest `46bbb83b4b8fa0a5dc7ee7f75b66d6a90960a4d56b679d680a1793d0e766ab43`, and source list contains 7866 rows. An independent SHA-256 comparison found 10 changed rows. Each recorded digest below matches the captured source at `/Users/ueli/.l/3f08/s/main`. This is a point-in-time comparison; shared sources can continue changing.

| Path | Receipt SHA-256 | Live SHA-256 | Snapshot matches |
|---|---|---|---|
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔤️txt/🏅️standards/🔖️utf-8/🪆️subsets/✳️any/✏️editor/🦀️.rs` | `f309eefab8dda600d0746cfbcb906e1b4f4970b95ffc61b25abeae05df858b18` | `c7ff005e75bb236f8bf4cd124cfe4082ac8f86c37db37fe271190233447a66b9` | yes |
| `🧰️framework/🔨️modules/🎒️pack/🔤️json/🛫️encode/🧭️tree/🦀️.rs` | `88896c43c7b3fc5b8723382f833481f760ef6a9689268f28e9c91c8b3352b0fe` | `9fe3c7034764fc967f37890d874d25682a75ddfe1c0099525aa9995a10ae8cc5` | yes |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📬️paged-one-item/🧬️mutation-apply/🦀️.rs` | `633eb8972909be8faf5639a3fd797f007d0e1d2ea86f178a5f96abdad499952f` | `3f4b95160978de61dfc85e9bdf4ca7e7189f5a18104672746611a0022a61b4d7` | yes |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⏪️time-travel/🪟️panel/🖼️sections/🦀️.rs` | `ceb7790318e0e77356fa867cca1b02726e88dd8d8b5c800b394aa525749aa567` | `fd651454f92d02f83b134a27404659d809710ccb8701e1614bf5f9439a6790a1` | yes |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⏪️time-travel/🪟️panel/🛬️lifted/🎮️command/🦀️.rs` | `86cd2992b2a8081c4fba6e64ebfa4e2bdedc6b9f05b1bf24ad8006c43df7d4d0` | `2993f601e5610994084bb1c4434e82cf5c3e6fa89018b408ff01add9afd66510` | yes |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/📥️staging/♻️reactor-lifecycle/🛎️app-cell/🦀️.rs` | `ffeeda5f85a7d735fa06c00e48d550792b5facea86ba74addafae9b0652d6883` | `6b0377d9b4b51b2692ecf8b13889fa8c9b38c736bffb4887bcb989eb6f4caae5` | yes |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/🌀️poll-kernel-turn/🦀️.rs` | `ac3770f484ada5873de94f1bf18bc0cc4ed3b6a22797c5bf67b9e082a12f2ade` | `f43e301f8f04b114d02729b90f095840f7fa3c044f519cd530187be65ffb650d` | yes |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📬️publication/🦀️.rs` | `1039a60b2ce2e1c9d645ed431560d43145aeed69bf778b1be3feaa3041c35671` | `20c6c910f5d36248db7e31fbb6ae7390b412899ea44ca49205eecd9fe7007158` | yes |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧱️construction/📦️original/🦀️.rs` | `97b1ec076c5e9c78722742706e92d49efd5660a344db1f57ec4493b5fec296ff` | `ddf2c8dd6a31d4b4c6c62ffc566ba1ec890d445566b6bb4b96cd28bccad3b834` | yes |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/♻️retirement/🦀️.rs` | `f30bb220bd8833560ea7bdbf074ca3ae6fac7d71a6db8e0782f188812c622421` | `46cbb759f67e6d20c43641e94e04831d3e1419454d822c90774a1df7d84f57da` | yes |

## BIM font producers

- `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧰️kit/🦀️.rs`: receipt and live both `34cfcdbacb71202f558465b9d2300b8d35b6fee928b35280458e4b5fcd48943e`.
- `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🖌️render/🗺️plan/🦀️.rs`: receipt and live both `9d5bd8f207eb2e80cf5a3165f4b264dd3db6d9e53c834fd7e41f4edde47af1d3`.

The plan producer declares `Anta` and emits `fontFamily`; editor kit emits the same constant. Matching source hashes substantiate inclusion in the recorded source set, not actual browser rendering.

## Earlier actor close fault

The new live-only changes include staged projection in mutation apply, deferred-retirement ownership in app-cell, and polling of runnable deferred cleanup. Those mechanisms could affect actor retirement or timing. They cannot establish that the previously observed `Complete` with nonterminal retained owner is fixed or caused by any particular changed file: the original diagnostic did not identify that owner or prove its relationship to the earlier canvas error. A strict fresh publication and reproduction, with owner scope in any repeated close failure, remains necessary. The current published component predates these live changes.
