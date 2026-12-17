# Repo CLI Source Boundary Census

The frozen release attempt `20261216T063429738Z-20340-wd1vik` stopped during source admission on the held `4b5bf3683536` cut. That cut's Repo CLI library is 18,948 active lines, while the registered limit is 18,500 lines. The two executable entrypoints count separately.

The [census runner](cli-source-census.ts) gets cfg from the repository's Rust tool and applies the same cfg normalization, authored Rust closure reader, and line counter as source admission. It compares file SHA-256 values across frozen and live closures. Repo's source admission independently reproduced 18,948 for the frozen library. The source pin remains live so the result can be reproduced.

| macOS arm64 release target | Frozen active lines | Live active lines | Live authored files |
| --- | ---: | ---: | ---: |
| CLI library | 18,948 | 18,293 | 114 |
| `repo` | 279 | 279 | 1 |
| `repo-dispatch` | 64 | 64 | 2 |

The first normalized read saw the exact same closure in both locations. By the second read at 06:41 UTC in `20261216T064103712Z-28520-51xtx4`, a concurrent script-runtime adoption extraction removed three owned sources of 204, 228, and 232 lines from the live CLI library. The caller grew by nine lines. The live library has 207 lines of authored headroom. The two executable closures are byte-identical across the two reads. This is a closure census. Live compiler admission still needs to check the selected graph and generated source obligations for a new cut.

## Proposed durable extraction

The [direct-tool-spawn policy](../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚖️laws/🧰️direct-tool-spawn/🦀️.rs) already has an independent domain root. It owns 3,115 active lines in 27 authored Rust files, including its nested raw-process policy and shared policy parsers. It uses no app crate paths, manifest-relative environment macros, or compiler-generated source. Its existing dependencies cover filesystem observation, file hashing, owned Rust and ECMAScript syntax, tool registry and serialization.

Wire its existing entry as its own Rust package and have the CLI's `tool_spawns.rs` import it. The CLI keeps operation selection, Git probes through the owned tool interface, language, cancellation, progress and output unchanged. The census replaced only the two-line mount with the proposed crate import in memory and reran the authored closure reader. The frozen library drops to 15,905 lines, and the current live library drops to 15,250. That releases 3,043 exclusive lines and 26 files from the CLI closure. The shared ordered JSON source remains directly reachable through tool declarations.

The same read-only projection used actual compiler cfg for Linux x86_64 (`20261216T064207768Z-29561-8qhvr0`) and Windows x86_64 (`20261216T064203343Z-29431-5622yz`). Linux current/projected is 18,283/15,240 lines. Windows current/projected is 18,363/15,320 lines. These passes analyze source admission only.

Prove the extracted owner with its existing Rust tests and the neutral tool-spawn fixtures, rerun the source gate on the exact new cut, and then start the one-job signed release. Keep its independently held cut until the pair passes private publication and recovery. The census used read-only inputs.

## Landed extraction

The typed policy facade landed in the live checkout after the replacement frozen cut was sealed. The subsequent macOS census `20261216T065437607Z-46705-zy5hui` measured 15,209 active CLI library lines across 88 authored source files, leaving 3,291 active lines before the authored cap. The policy owner has 3,224 active lines across 28 files. The CLI shim fell from 116 to 73 lines. Both executable entrypoint closures match the earlier cut. The replacement signed lane remains on the pre-extraction snapshot, whose CLI library passed active source admission with 18,294 lines across 114 authored files.

