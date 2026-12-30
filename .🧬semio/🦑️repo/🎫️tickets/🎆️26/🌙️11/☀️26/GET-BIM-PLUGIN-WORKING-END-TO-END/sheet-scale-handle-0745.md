# Sheet scale handle correction

The 0737 draft accepted a press within eight pixels of a selected viewport's scale handle, then treated the release x coordinate as the exact corner position, even when the pointer had not moved. A click could therefore change the scale; a drag could also jump according to where inside the handle it started. Nonstandard scales could snap on a stationary click.

The scoped change records the press position, uses its horizontal displacement to calculate the new width, and requires four pixels of travel for both the preview and mutation. It retains the existing cropped versus uncropped padding calculation and only writes the viewport scale. The shared vectors cover stationary, sub-threshold, offset and centered drags, and cropped and uncropped windows.

The exact 0737 object projections are:

| Input SHA-256 | Output SHA-256 | File |
| --- | --- | --- |
| `9233cab175b984d2cc8314ffde0ad47aca4edaac20bdb14642106e59b5f4d66b` | `23260b1b7985573cc9c042906467463362f6915409fb37e7144352d7bcf798ef` | viewport gesture |
| `b6a7248abbbad5f2279f21f466296c6111e89b69c08e1e78d1fac7dabe5a0bce` | `07043046d2786b3e2c5861135ae41fa62b0aa7d3b065db69ac21532ec24e72fa` | viewport gesture unit tests |

Objects are in `🗑️generated/sheet-objects`. The new production fixture `🧫️scale-handle.json` has SHA-256 `9500f6bad4b5832ea1de0ce1794fd901bad9006120a6a38c34264718caf84ea8`. The matching focused changes were also applied to live source and tests after verifying all replacement anchors occurred exactly once. Their resulting hashes are `1a1a34fbcf35493c5f2e00088c2a333507f0c9c31b3f0d7c6eb4de3d116c2b4d` and `069a6dfcb7c711d23478561a36f47ede4b840628e1b8df2e1ab8ea759cfcc3a0` respectively.

`repo tools exec --light python3 -- <ticket>/sheet-scale-handle-check.py` passed in run `20261230T074523641Z-65217-e794jr`: it compiled and executed the exact extracted 0737 `follow`, scale series and nearest-scale implementation against all six vectors and independently checked their logarithmic results in Python. It also checked the release and preview travel guards. This focused harness does not compile the full native gesture unit-test crate; that suite remains required for release verification.

## Horizontal travel correction

The first correction counted vertical movement as a drag even though only horizontal movement changes scale. For a nonstandard initial scale, vertical movement could still snap the scale. The 0749-relative correction requires four pixels of horizontal travel, and the fixture adds vertical-only and drag-away-then-return cases. It preserves the first projection above for history.

| 0749 input SHA-256 | Corrected SHA-256 | File |
| --- | --- | --- |
| `23260b1b7985573cc9c042906467463362f6915409fb37e7144352d7bcf798ef` | `414c7545be9aac31483cc0a520ee2961514d0e4fa0404c0950e912ccfc7f062a` | gesture |
| `07043046d2786b3e2c5861135ae41fa62b0aa7d3b065db69ac21532ec24e72fa` | `94c63b460f689c6228b4c4375df5d1ad28572621279df431a01dd013a84a638a` | unit tests |
| `9500f6bad4b5832ea1de0ce1794fd901bad9006120a6a38c34264718caf84ea8` | `8938f0861e15da79435b3c9927d53b0979c95b4ff6adfd0d8f6d169773321a04` | shared fixture |

All three corrected objects are in `🗑️generated/sheet-objects`. The corresponding live source and test hashes are `ed81206c52e5135189a8eb0de83053b58c253580ef27fb0e572d26fcf46af466` and `a3b37c0e3a3056599195cd7374a454e0d3f574cf56f969dd74f2e6ce928fc0be`; live fixture bytes match the corrected object. The refreshed focused harness run `20261230T075130659Z-41339-etatju` compiled the extracted corrected Rust and passed all eight vectors and the independent logarithmic oracle. The full native unit-test crate remains unexecuted.

## Artwork layer peer review

Comparison of artwork object `a256fb2200e2d0e0f92680030acefbbdc9e380897c1b5ed79a7303f115f0a08b` against frozen source `5dfdd8066f2fd5e04f3bfc79d5ba7e935d51bdbfa4cd6eac5cc668a122c28d09` found the record order preserved: meta, paper and viewport underlays and drawings, marks and findings, selection, then overlay. Empty and nonempty artwork each contain at least one record. The retained key covers the drawn layout and drawings, active sheet, locale, terminology and underlay scene; pending or faulted inference bypasses reuse. The frozen underlay scene compares by retained scene identity or both-empty state. The retained `Arc<str>` satisfies the generic cache's `Clone`, `Send` and `Sync` bounds. The composed output still copies cached artwork bytes on each pointer frame, but does not serialize those records again. This is a source review, not a native compile or an end-to-end rendering test.
