# Native MCP Startup and Version Coverage

The untimed Warden history refusal in `20261217T070415889Z-85114-y8kxpi` verified initialize, discovery and the returned refusal through the explicit public launcher. It observed stable dispatcher SHA-256 `ab7a4a28bbaaaea55cf63d768bc0b6d7ce6f5c43b70054d169c34feab5678cfa` and active frontend SHA-256 `668def8a1d9a5f80ce6ea7caa903ef653aaea016f19c9442568313a46889e62a`, generation `66d9093464359da5ec3db5523cd496eab2aac3a1ed7e33bb596c615c0defb884`. MCP server version `1.0.0` alone does not establish a catalogue or frontend identity.

## Timing provenance

The historical reports in `20261217T021852369Z-25942-bn2s4j` and `20261217T022149961Z-28879-qkhods` both label the active frontend digest `668def8a…` as both dispatcher and frontend. [The probe driver](installed-startup-native.py) then used `shutil.which("repo")` in its governed command environment. The first pressure smoke independently observed that this PATH resolves straight to the signed generation binary. The historical 8.501/9.220 ms help/version p95 results and post-suite 15.138/17.497 ms results are **direct frontend repeated-spawn timings**. Both sample only help and version after warmup. They do not measure stable dispatcher latency or MCP initialization. The historical private-install check `20261216T102933109Z-68778-fq9gqa` explicitly separates dispatcher and direct help measurements on a different signed pair. [Historical measurements](installed-startup-measurement.md) [Private-install check](follow-on-release-qualification.md)

## Measured stable-launcher MCP startup

Repo run `20261217T071900260Z-96652-o4ahxb` executed 20 serial fresh processes through `/Users/ueli/.local/bin/repo --repo <workspace> mcp codex` at 256 MB with automatic reinstall disabled. Each process replied to `initialize`, then served `repo://build-report-schema` as its first resource request and exited successfully after input closed. Each reply matched the authored resource URI, MIME type and parsed JSON document. The parent recorded monotonic time immediately before process launch and on receiving complete response frames, before JSON validation. The first call phase includes sending `notifications/initialized` and the resource request on one flush. There was no warmup or sample exclusion. The OS caches remained in their ordinary state.

| Response boundary | First | p50 | p95 | Maximum |
| --- | ---: | ---: | ---: | ---: |
| Spawn to initialize | 6.771 ms | 4.436 ms | 6.771 ms | 53.515 ms |
| Spawn to first resource | 48.080 ms | 18.059 ms | 48.080 ms | 65.697 ms |
| First resource request to response | 41.230 ms | 13.024 ms | 25.774 ms | 41.230 ms |
| Initialize response to first resource | 41.308 ms | 13.111 ms | 25.820 ms | 41.308 ms |

SQLite independently reproduced all four nearest-rank percentile pairs in `20261217T071932797Z-97172-atg8zp`. The timing run retains all samples and before/after device, inode, size, mtime and digest equality for the launcher, active pointer, dispatch record and frontend. It saw the same generation and executable digests as the untimed pressure probe above. Pointer SHA-256 was `de74bf9d880f2ebc4d38b6d53dbe0595c00aaf2199bb36b805df6001124f95bd`. The dispatch record was `a58bc9a69c4cabd1d89b682ae7ab7f14acc350abb71cae5390687dd0c3f8bc33`. The embedded schema matched authored SHA-256 `c0f16b087bf41a6b9f5e4e4da5386ba377f8c57286186926ac792fb79d5c5513`. This measures fresh MCP processes on one installed generation, with no build child, remote service, or live graph. It does not establish a performance threshold.

## Reusable proof coverage

| Result family | Current source or retained proof | Installed coverage |
| --- | --- | --- |
| Build-report schema resource | `build-report-mcp-e2e.py <frontend>` asserts discovery MIME and exact embedded document. This is included in held and installed public qualification. | The baseline passed in the older installed suite. It can exercise the exact public dispatcher when passed the absolute stable path. |
| Typed `plan_task` | `build-plan-mcp-e2e.py <frontend>` checks graph-free discovery/refusal. `build-plan-mcp-validated-probe.py` links the exact plan fixture server when it has retained generated pattern dependencies. `remote-cache-status-mcp-proof.py --check-task-plan` proves the newer decoder in a small link. | Earlier real request through the stable command completed on an admitted current graph. The later graph-gated suite refused before MCP due to absent head. Keep live graph outside cold baseline. |
| Ordinary remote cache status | `remote-cache-status-mcp-proof.py` builds an ephemeral exact-source MCP probe and validates typed fixture output with Ajv. The fixture child excludes remote contacts. The newer typed failure work has its own pending result proof. | Connector advertises the tool. No installed exact native status-result smoke was established in this audit. |
| Warden pressure history | `remote-cache-status-mcp-proof.py --check-pressure-history` runs the existing portable vectors through exact native MCP and validates success and closed unavailability with Ajv. | Explicit stable startup served discovery and rejected `pressure_history` before dispatch. Current positive installed wire evidence is missing. |
| Exact Semio action receipt | `mcp-action-receipt-wire-proof.py` is a decoder/identity proof despite its name. `action-receipt-mcp.py` is the full signed-candidate public probe for matched, wrong and absent receipts under genuine Products custody. | The retained older q4 public control refused the selector at discovery. The current connector advertises both flags. This audit found no positive installed exchange for the current typed response binding. |

Two older signed controls remain in ticket custody. `🗑️generated/fq-b0Z0hT/release/{repo,repo-dispatch}` comes from source `eb2b9c99…` with frontend digest `79df10b8…`. `🗑️generated/fq-dZgE6v/release/{repo,repo-dispatch}` comes from source `39c037a6…` with frontend digest `714f8e78…`. Both release receipts declare dispatcher `87202634…`; the ticket’s signed recovery evidence already authenticated their full digests. Their source predates the current MCP families. The reusable current-source proof dependency capsule is `🗑️generated/ia-U7YPEZ`, producer `20261216T104645932Z-88956-t67jqg`, source `bdd9b31b…`, evidence JSON SHA-256 `94b002b893f3cf172c52b399a25fb7f73ae786dd658d411722c07fccffe3a8be`. The current-source drivers make temporary fixture binaries and clean them on exit. Reuse the pinned compiler, macOS 26.5 SDK and validated capsule inputs from the existing 384 MB runs.

| Portable corpus | SHA-256 at audit |
| --- | --- |
| `remote-cache-status-mcp.json` | `36a23b4b9950d213adc526f39df3e1ff085c08d672a75063ab612ba580a0a439` |
| `🏗️build-surface.json` fixture | `64205cbdbccdaa0b4d7acde14437a6e31e6c95b7f01c4c255182f8ff5dd8954d` |
| `pressure-history-mcp.json` | `14b44c75faea35354aaa82ea0aaff5c8280203eae2db03fa412b898cf88d5adb` |
| `build-plan-tool.json` | `d3f0ef5d24a760fc094abb1089d5d131eccd12e450f1287e850a40bb625dff9f` |
| `build-report-resource.json` | `70cba355372e99af04bfcc714a04ce618d6f2577e89b5ca122e5a2861616eb13` |
| MCP runner `action-receipt.json` | `d05bf87af67babbe4d7dde534bc2dcac0da30bbaafee3b0f46384602e7dc1164` |
| MCP runner `task-plan.json` | `6d5488e01e78f34f3a5ffd071f252e05c7a4487b55ca8e4da082c55a280618ec` |
| Startup sampler `quantiles.tsv` | `5bd1dec8950e7fe507c7e35f0d89a341db62ed298edd8fa1d1f9acaf0717692a` |

Evidence reads `20261217T071351648Z-92890-rhydzk`, `20261217T071409588Z-93143-miet3q` and `20261217T071428865Z-93388-1sgmcq` used 128 MB each. The audit and timing run made no product or installed changes.
