# Native Current Show Dispatch

The authored Repo CLI already dispatches all three current queries to Rust before the build runtime starts. The operation catalogue opts into `current-catalogue` and `current-graph`. After registry and language admission, the shell's native route uses `public_catalogue::read` for `show projects` and `show targets`. For `show project <name>` it uses `projection::current::read_project` and the authenticated project-frame renderer. The same ingress preserves separately held pins, explicit fresh requests and the inherited capacity grant.

The installed Repo generation `66d9093464359da5ec3db5523cd496eab2aac3a1ed7e33bb596c615c0defb884` reached the native route and refused the exact live storage declaration before reading a generation. The 15,565-byte current-graph worker contract occurs byte for byte in the installed payload. The current storage schema SHA-256 is `7b33c5dc61ea7914a7cddc4830e5166c3bc58091a2b2e2453bacbbc572a33f1c`. It only declares `directory-partition`. The embedded storage declarations in that payload all still include `mounted-image` as well as `directory-partition`. The physical reader intentionally requires the entire live schema to match the one it compiled against.

| Installed query with `--tool=semio --graph-policy=current --language=en` | Run | Result |
|---|---|---|
| `show projects --json` | `20261217T021517232Z-22454-xzvcye` | Exit 1, native admission refusal |
| `show project @semio-tech/repo-cli-command-tree-rs` | `20261217T021520965Z-22471-6tskj5` | Exit 1, native admission refusal |
| `show targets --json` | `20261217T021523124Z-22502-npwoow` | Exit 1, native admission refusal |

`show-native-storage-contract.py` opens the current pointer and extracts the embedded schema from the selected Mach-O without starting it. Run `20261217T021651761Z-24314-i1tdqb` confirmed the two different backend inventories and the exact worker match. A retained release compiled with the current storage contract is needed before repeating the installed result checks. No dispatch or custody code changed.

## Independent Output Proof

`show-native-projection-probe.py` compiles the current Rust catalogue and project-frame modules under a 768 MB Repo capacity grant. It authenticates its retained dependency archives against the q9 producer's crate identities and SVH sidecars. The complete project record is rendered by the same frame function used by the CLI. A dependency on the installed frontend's stale schema is unnecessary for this isolated renderer proof.

Run `20261217T022256082Z-30573-gdw7cr` matched all three project names, all three target names, and the complete named project frame against Python's JSON decoding and UTF-16 sort of the existing neutral corpus. The production Rust checks also refused unavailable and unknown projects and a wrong frame fragment, and honoured a cancelled catalogue. The run did not read an installed or live physical graph generation.
