# BIM outline cursor source audit

The action `bimOutlinePage` writes a window-local cursor keyed by exact surface/view/revision anchor, using an independently merged generation. It does not change document, selection, pointer or gesture state. Its anchor must be nonempty and at most 1024 UTF-8 bytes; the offset must be a nonnegative JavaScript-safe integer. `outline_offset(anchor)` returns zero for another anchor or failed usize conversion.

The frozen base and current worktree hashes below are observations, not proof that the candidate parent has those preimages or that the worktree changes are limited to this task. Review against the final candidate ledger before producing content objects. Paths are relative to `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/`.

| File | Frozen base SHA-256 | Current worktree SHA-256 |
| --- | --- | --- |
| 🎮️commands/🌳️outline-page/🦀️.rs | absent | 43a907d6c7c3f937d0636bda9f00eb14a06c02c0c53b308aa8ff009862a77433 |
| 🫧️transient/🦀️.rs | 5655f0e8d902f55dec070313862a096959f971b4ec293f9edb38e7a943d60467 | 17abbef4d589fb4a02520b0ea8bdd0457859028ab405c59082757625664e0119 |
| 🧵️gestures/🦀️.rs | 86415143be8e9430df3454f6e1371a19e5a13807f712105d76c049643171a5fc | 78e7076983ffab03eeaf131c59a11b999e901ad1a59dae69072ea82bae59f52f |
| 🦀️.rs | 9801e8b61a84f4a024ca3edced25eddb59977427468e7ad27d5a4fc80f7ca83b | c317827daa01bba53c87417074719d91f9f81c25d07fc1b01914062f942c79cb |
| 🔀️args-bridge/🦀️.rs | 9ad4170b3531d320efb8ad99792a55c30aada0431a7b1b8e023aac8f0168e980 | e67963bedc7cf1be06526b383763806b2e8c68742b37c33809fbf92113e4ed53 |
| 🗣️terminology/🎮️command-and-argument-labels/🦀️.rs | 5a149c6efc834c8d51b78a2ab8fa78a8b6dc3af0f8b9f0613dbdfd22937ebe51 | c51f8f62f98a6dae12a80146bdd00404768ac762d78c82a752289db68ac39ea6 |
| 🫧️transient/🧪️tests/🔬️unit/🦀️.rs | 9d0ac1abe32e48db06b7fe4bc38c0b809e35b209b60269bdd546d2c912e84b14 | 688077199ce4d9601b116ce07111507e2140b43c4cc1b4f0b36f80463d6a7c52 |
| 🫧️transient/🧪️tests/🔬️unit/outline-cursor.json | absent | 5da9d981dfcc4779ad690d4e12cb01283c7c232d94ba03e29f84d738de99174e |
| 🧪️tests/🔬️unit/🦀️.rs | 49d19bc9585562e347c3b16111c92e00dcbd06ff0d97d67ab6a457b666946c71 | a81602f9d66263d53854a7eb58ad3c78d47b59689a1c92b24f1a46376a860f98 |

The language-neutral vectors agree with an independent Python oracle. The modified Rust files parse under rustfmt. Native compilation and Rust tests have not run. The play-app refresh scope must dirty the addressed window when the outline cursor changes, and the Plan/Section consumer must supply the anchor and cursor to its outline.
