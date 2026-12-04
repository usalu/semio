# Retired Unit Verification Artifacts

On 2026-12-03, 18 superseded native verification executables and three disposable synthetic Go compiler cache copies were retired from the ticket's generated area. The retained files include the newest executable for each verified route, its reports and receipts, and the fixture inputs.

Physical space available on the workspace volume increased from 15,210 MiB to 16,781 MiB. The removed file allocations totaled 1,650 MiB before APFS sharing. The exact artifact names and the measured before/after counts are recorded in `🗑️generated/buildhelp-retired-unit-artifacts.log` while the ticket is open.

A second pass retired six idle executable copies to make space for the Linux devcontainer proof. Available physical space increased from 14,774,348 KiB to 15,295,268 KiB. The latest typecheck, Go, Python, and WIT binaries and their reports, receipt stores, and verification inputs remain available. All C++ executables were preserved for the pending paired proof.

| Retired copy | SHA-256 | Retained executable |
|---|---|---|
| `tc-config` | `a8b16fa91f24905e1f0531b4f821b7f4d0b501818956b69b798f1bab06701f6b` | `tc-config-leaf` |
| `tc-config-v2` | `8f6f6b27965b161357296c71de76574f5e40b1bef25fe1f83eb03b94122a8a43` | `tc-config-leaf` |
| `go-action3` | `8bcdd9124516ffcb5f3dfda994b121aca5b0eaca6817aa8d62892c7dd35ac005` | `go-run3` |
| `native-go-preparation` | `fed4a7d4264a0c0f094e15574f087b91b8c714c2d5f96491fa64eba56e73134e` | `go-run3` |
| `python-exec-publish` | `05e0deedfa3c24a6b23b18b9f1d8df376a4d981104d7fbd4cec1ce3b1414c13d` | `python-run-final` |
| `wit-exec-final` | `dac8d2271ac06f7223af7101e176f5a8ab3b44ca722c8c7f2411e40e32c0ab65` | `wit-inventory-final` |

The third pass retired only the seven superseded executable copies below. The latest Go, Python, WIT, C++, TeX, and .NET binaries remain alongside the original source inputs, logs, and receipts. The independent retained .NET comparison executable remains in `tex-action`. Available physical space changed from 14,710,096 KiB to 15,070,128 KiB (+351 MiB) during removal.

| Retired copy | SHA-256 | Retained executable |
|---|---|---|
| `cpp-action1` | `57b47ef97a5f315808eb1221deeb09aada1e78038a1fb2aefe813174dfacff28` | `cpp-dag` |
| `cpp-action-final` | `a0cf831f8af54fc5fdd43250059c0b0168a68abf26f685802ea8eb1041f48aed` | `cpp-dag` |
| `dotnet-action` | `05691d158d40b2d5eef42525ade971136cf59dd0b2767bf2a0c1366e542ec2cf` | `dotnet-generated` |
| `dotnet-action-final` | `9b9e7dab1f04b33e4826f611be446808d749a5d76beee6094e85a818295b2b87` | `dotnet-generated` |
| `dotnet-scoped` | `bdb9941e795d1426686062d6240e5f7a677644db5e4bc57e7f461da45b1822b1` | `dotnet-generated` |
| `dotnet-sourcelink` | `85516dbe4c4d0faed3f4cf67e06b694e9c9bcbb66d3127497e7a074ab891b414` | `dotnet-generated` |
| `wit-run-final` | `3a34eefbdedc4648183740289bf53d582ce21ca5e676051cf79c0104e42235da` | `wit-inventory-final` |

After the TeX DAG comparison settled, the three superseded executables below were retired. The final TeX coordinator, retained comparison binary and the original proof remained available. Workspace availability changed from 15,934,640 KiB to 16,219,644 KiB during this operation.

| Retired copy | SHA-256 | Retained executable |
|---|---|---|
| tex-dag | 8dcb93b1c7148b229929fdcb0d2b6555ec6b80ba2d5b35b75b604cf72c43c2d7 | tex-coordinator-final |
| tex-dag-tracked | cbdcc86d6ea448f400e2f084e75a4c545d77b4966f8876d836a8c38dc24ab06d | tex-coordinator-final |
| tex-coordinator | 3786d6f02d88c4cd3a3a3991fc1055ca7ac99e8d3b9f7823819c0dfac650868c | tex-coordinator-final |
