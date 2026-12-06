# MCP exposure validation during the native build

The frozen b9a28 macOS executable passed all eleven public planner groups. The official SDK then lost its stdio connection during initialization. The Rust server reported precisely two build catalogue entries with no MCP exposure decision, stage lock and stage cargo. Production startup embeds the documents in the executable. That release has been withheld from installation. One separate public CAS fixture also required its private output directory to be created.

The MCP crate now checks coverage while compiling its policy into native argument tables. Its public server and Cargo build share the same operation/subcommand coverage rule. An exposure for a whole operation covers its children. Individual tool and explicit exclusion decisions cover their named children, and the fleet policy covers its generated run route. The runtime keeps its additional schema, duplicate and exclusion validation for externally supplied documents.

The actual current Rust build script produced its argument tables. Its coverage function returned precisely the two missing commands on the frozen documents and none on the updated documents. An independent SQLite implementation agreed on the neutral cases and both omissions. Locked macOS physical preflight passed all 380 first-party units across 435 units.

[Release qualification](🗑️generated/routes/dashboard-cache-macos-qualification.log) · [Native build verification output](🗑️generated/routes/mcp-build-coverage.log) · [SQLite verification](verify-mcp-build-coverage.py) · [Physical preflight](🗑️generated/routes/mcp-coverage-macos-preflight.log)

## Independent sealed and live checks

`verify-mcp-build-coverage.py` uses SQLite relational anti-joins to compare the authored catalogue against tool and exclusion decisions. It matches all three shared neutral cases. The sealed b9 catalogue SHA-256 `f53f1ed618604ca2f836c2270aa83347cfe268cb00b2d8e1b8e7f7b9d070ec8f` and policy `525d6399fedda5d1c9c21bc1b577431cc22c5f599943e7f24b23e027e76a01cf` have exactly `stage lock` and `stage cargo` uncovered. Current live catalogue `1f868af815d64764d3f4301773931e94d1e383f15fa9565950791872fb508ac5` and policy `086fc4ee52741759df4f75181349d8e3a3b52ec0ec2b320026bc92749fba15b5` have no uncovered rows.

The frozen b86 executable SHA-256 `b86e03b9da3b7942ef71cff607bca02d9426c0d35bf60ce5076d8660b7ebdcb7` was verified before and after each actual `mcp codex --repo <root>` JSON-RPC initialize. Against both the original physical sealed b9 root and the current checkout it exited 1 before output with `mcp: catalogue rows neither exposed nor excluded: stage lock, stage cargo`. Thus the original failure is not an artifact of a synthetic policy fixture, and updating current checkout documents does not change this frozen executable’s embedded policy. A freshly built executable still needs its own real SDK initialization and tool-surface proof. No interactive dashboard was started.

The standalone CAS status check passed on the same frozen executable after creating the fixture’s output directory and using the production test working directory. [CAS receipt](🗑️generated/routes/b9a28-cas-verified-staged.log)

## Corrected and historical inputs at compile time

The same sealed Rust build logic ran twice with its document inputs bound to physical sealed files. The corrected 95842 documents produced argument tables. The b9 documents halted the build and named both missing commands. This isolates the policy check from the runtime server and exercises the exact failure that escaped the previous release.

[Native compiler harness](verify-native-mcp-build-coverage.py) · [Both compiler outcomes](🗑️generated/routes/mcp-build-sealed-policy.log)
