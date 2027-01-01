# Plan outline integration — live source

The retained Plan layer indexes distinct, known non-library IDs from filtered region and polyline records; text-only records are not pointer targets. The mixed outline scene lane serializes at most 64 rows from the shared OutlineIndex. The request context supplies the window-local cursor and revision/view anchor. Cursor changes now dirty the addressed window body without dirtying engagement state. The live Plan layer reuse check rebuilds the index when the same geometry resolves to different entity IDs.

Added a Plan scene regression and page-action refresh fixtures. Tree-sitter Rust parsed the changed Rust files without syntax errors. No Rust compiler, test runner, mounted interaction or browser ran: the governed Python launcher was denied admission by host memory pressure and was cancelled. The scene test and fixture remain unexecuted.

This is not an exact release candidate. The frozen am/01 Plan has retained sun, Sight cropping and underlays and the staged play-app uses a retained shown model. Those exact sources require a separate rebase and review; no frozen object or release receipt was changed. The live outline index is built synchronously during a static-layer rebuild and has not been measured on a large model. An independently validated neutral fixture and browser selection proof remain outstanding.

| Live file | SHA-256 |
| --- | --- |
| `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🗺️plan/🦀️.rs` | `62015f3dd7c7e24d8fabb80956cf2dd40731be5f3b3addf9c1c142360fd0ef61` |
| `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖥️play-app/🦀️.rs` | `dbcb6124e60b571137d9a6f59f5f555735adc8efa676d1f0e39ebea77535f616` |
| `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖥️play-app/🔄️refresh-scope/🦀️.rs` | `b1700ee31c8f14abedb8af5af40831932e538c2b461b2079c5294ee18a2a0571` |
| `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🗺️plan/🧪️tests/🔬️unit/🦀️.rs` | `93d379f94c3e0c68500dc779cf9414a21faa314bca75c74bcfd785f2d90d0154` |
| `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🎯️refresh-scope/🗂️fixtures/🔣️.json` | `793b73cc4d6cbbf4d75051554696fad1c73c76e6b8e360db86cd2de6a37445c2` |
| `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🎯️demand/🦀️.rs` | `54557135fe33ff9301ef1f7e691d626d25a293cd11c53a56db6872859777fbdf` |
| `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs` | `ba06bf7d0d6b665d7cbd9d7dd76711b87dedbb620b902494b7391054ee03127c` |
