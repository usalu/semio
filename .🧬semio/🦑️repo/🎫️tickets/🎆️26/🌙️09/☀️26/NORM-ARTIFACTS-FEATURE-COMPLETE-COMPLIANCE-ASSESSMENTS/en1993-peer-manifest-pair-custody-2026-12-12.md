# EN 1993 Peer Manifest Pair Custody

The local archive `/Users/ueli/.local/share/semio/source-recovery/en1993-peer-manifest-pairs-2026-12-12.tgz` has SHA-256 `ff7ca99931b5384ee00bcb23f8ad92e70625650e2bb6c0ed1a301eece7f60cf0`. It contains a manifest and eight base/peer TOML pairs, independently reopened and checked against all 16 recorded SHA-256 values in run `20261212T142855207Z-43289-fl67bv`. All bases matched the live bytes at capture; peer bytes matched g1-server segment `000000001464.jsonl` and the content-addressed store. No live manifest was changed.

EN: The peer adds test-support feature selections in dev-dependencies for EN 1993 diff/model; four manifests also add the relevant companion crate. These are test dependency changes and are not evidence of additional normative implementation. DE: Die Gegenstelle ergänzt Test-Support-Features in Entwicklungsabhängigkeiten für EN-1993-Diff und -Modell; vier Manifeste ergänzen auch das zugehörige Companion-Crate. Dies betrifft Testabhängigkeiten und belegt keine zusätzliche normative Implementierung.

All paths below are relative to `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations`; exact complete paths and HLCs are also in the archive manifest.

| Manifest path | Live base SHA-256 | Peer SHA-256 |
| --- | --- | --- |
| `🔥️fire-fatigue/📦️packages/🦀️rust/Cargo.toml` | `80d8e5be15a38442e2192d9e6fab9f5d351a3c3daf9056f763ee9f74f137780c` | `2516b3baa3fae4b71ac7eb5cc3f4499853bf00710bf2754a4471f38c6dbc7b49` |
| `🔧️param-section/📦️packages/🦀️rust/Cargo.toml` | `e00536023e1fa060340abbdfc4c2b3bb4ebe16affe911b996856315e9393247f` | `540476ba31676bdc0ce2a54acab42eeee5cdec4d97273a16771d8f1a426fedf4` |
| `🔩️connections/📦️packages/🦀️rust/Cargo.toml` | `9bbd8ac5b017e4a3b756dfb9b06954bd774267ca082259184cce2a7a6b684e87` | `d0761d4e948137aa42f4fb8e01e53e7e539c079a1a2754566d1062bdc740d29a` |
| `🔩️joint-actions/📦️packages/🦀️rust/Cargo.toml` | `75d7907b62eb17d2b0faae27d434279dc961a926f77515ce4fde2c279b0d19cf` | `d48236eb385a8324a6965b2464de676816d6beadff8a1f2b1741821fe89fcb5d` |
| `🔩️joint-beam-more/📦️packages/🦀️rust/Cargo.toml` | `d4e7d1bb8fd7faed4ddbba80d92466609d744e1f672523870cbbcfe603715d31` | `f377c1948c3bc6afe5433bd5f5df5882773fd3a3b0f84fc2916a27cbb6736624` |
| `🔩️joint-category/📦️packages/🦀️rust/Cargo.toml` | `c1e25738a855877831811def09c9ae0c30448905b76ccf9a59ee7c73c8be5eb9` | `4f374946534a222c04bb9c9e31883b84f55335b033884ae8a78acb86c3df9db7` |
| `🔩️joint-row/📦️packages/🦀️rust/Cargo.toml` | `db2fa09c8ffcac1274f2f3c19a2afdf2eba316e7f07ae2209ae769cfc5560908` | `8fe8c64265dfbaaf7646cd8f2045200acba1ee030f6d8641aabfec10b558d8d7` |
| `🔩️joint/📦️packages/🦀️rust/Cargo.toml` | `c7864832cb29d47ba4b5bebb8796c6eeb0a4814e57cdc2e0d5cbf4b937e81637` | `71cb7e5a52a54244402dce7c3c21781c36f1d98d9063a0f124ddbb05efa0bd5e` |

The archive is local custody, not fleet replication or an automatic merge. Recheck both the live preimage and current peer head before any integration.
