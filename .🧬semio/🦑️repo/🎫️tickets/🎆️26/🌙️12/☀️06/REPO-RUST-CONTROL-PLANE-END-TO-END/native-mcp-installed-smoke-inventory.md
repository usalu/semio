# Native MCP Installed Smoke Inventory

The inventory joins the authored MCP build policy with the operations that declare Rust handlers. This is operation-level ownership. A handler can still decline a particular subcommand or selector. The native MCP runner chooses the installed native frontend for these operations. The fastest useful smoke exercises one real structured response and checks the requested selector and resulting command.

| Published surface | Existing portable coverage | Installed coverage and next action |
| --- | --- | --- |
| `capacity_status` with `pressure_history: true` | `pressure-history-mcp.json`, the `capacity_status` rows in `🏗️build-surface.json`, and `pressure-history-mcp-proof.py`. The current Rust runner and typed reports passed with an injected child. | First priority. The currently exposed Repo connector still advertises only `[--json]` and has no `pressure_history` input. A fresh installed stdio process can distinguish a stale connector advertisement from a stale or miswired executable. The native branch reads retained Warden checkpoints without taking a host sample or touching the build graph. |
| `remote_cache_status` | `remote-cache-status-mcp.json` and the matching build-surface vectors cover the native command and typed report with a fixture child. | Follow up on an identity-checked install. Use the same stdio exchange with `{"language":"en"}`, require `["repo","remote-cache","status","--json"]`, and validate `data` against the authored RemoteCache `Status`. Actual configured status uses bounded read-only protocol probes. Keep this separate from a local-only smoke if peer readiness is unknown. |
| `cache_status` with both exact receipt arguments | `mcp-action-receipt-wire-proof.py` and `action-receipt-mcp.py` cover bound argv, exit and typed receipt identity. | The connector advertises both flags. The existing signed MCP runner is the correct matched, wrong and absent test. Its matched case requires the exact retained Products fixture and should run only with verified custody. |
| `plan_task` | `build-plan-tool.json` and `build-plan-mcp-e2e.py`. The latest standalone Rust work separately verifies bounded typed decoding. | Already in held and installed qualification. A prior installed stable run and recovered native run exercised a real current-graph target with graph pointers unchanged. Use the existing discovery/refusal fixture for the graph-free case. The live smoke checks the existing graph and can be scheduled separately. |
| `repo://build-report-schema` | `build-report-resource.json` and `build-report-mcp-e2e.py` check advertisement, MIME type and exact authored JSON. | Already in held and installed qualification. This Rust-owned resource handler is the cheapest baseline, since it serves embedded schema bytes and launches no child. |

Catalogue and fixture reads were admitted in Repo runs `20261217T070103655Z-82389-0s37od`, `20261217T070137515Z-82854-iofnb1`, `20261217T070148945Z-83039-00uu2x` and `20261217T070211453Z-83293-dnv32i`. The installed qualification helper already hashes and rechecks the stable dispatch pair around its existing suite.

The cold 256 MB request against the installed generation in `20261217T070323535Z-84173-l18q6r` and the explicit stable launcher in `20261217T070415889Z-85114-y8kxpi` returned the same refusal. MCP initialized as version `1.0.0`. The signed generation `66d9093464359da5ec3db5523cd496eab2aac3a1ed7e33bb596c615c0defb884` omitted `pressure_history` from `tools/list` and returned `isError` with `unknown arguments: pressure_history` before binding a command. The public exchange used `/Users/ueli/.local/bin/repo`. The generation pointer, dispatch record, launcher and frontend identities were stable across that request. The launcher SHA-256 was `ab7a4a28bbaaaea55cf63d768bc0b6d7ce6f5c43b70054d169c34feab5678cfa` and the frontend SHA-256 was `668def8a1d9a5f80ce6ea7caa903ef653aaea016f19c9442568313a46889e62a`.

## Smallest installed pressure-history exchange

Run from the target workspace and set `REPO_STABLE_BIN` to the stable launcher for the tested host. The subprocess uses a 15-second deadline. Check signed generation and stable dispatch identity with the existing installed qualification helper before using a result as release evidence.

```sh
REPO_STABLE_BIN="$HOME/.local/bin/repo" SEMIO_REPO_SELF_REINSTALL=off repo capacity run --memory=256 -- python3 - <<'PY'
import json
import os
import subprocess

def frame(method, params, id=None):
    return {"jsonrpc":"2.0","method":method,"params":params, **({"id":id} if id is not None else {})}

requests = [
    frame("initialize", {"protocolVersion":"2025-11-25","capabilities":{},
          "clientInfo":{"name":"native-pressure-history-smoke","version":"1"}}, 1),
    frame("notifications/initialized", {}),
    frame("tools/list", {}, 2),
    frame("tools/call", {"name":"capacity_status",
          "arguments":{"pressure_history":True,"language":"en"}}, 3),
]
reply = subprocess.run([os.environ["REPO_STABLE_BIN"], "--repo", os.getcwd(), "mcp", "codex"],
                       input="".join(json.dumps(row)+"\n" for row in requests),
                       capture_output=True, text=True, timeout=15, check=True)
rows = {row["id"]:row for row in map(json.loads, reply.stdout.splitlines()) if "id" in row}
tool, = (tool for tool in rows[2]["result"]["tools"] if tool["name"] == "capacity_status")
assert tool["inputSchema"]["properties"]["pressure_history"]["type"] == "boolean"
result = rows[3]["result"]
body = result["structuredContent"]
assert body["command"] == ["repo","capacity","status","--pressure-history"]
assert body["stdout"] == "" and body["data"]["version"] == 1
assert body["ok"] and not result.get("isError"), body["data"].get("state")
print("Installed Repo MCP served typed Warden history")
PY
```

Use the existing fixture's Ajv schemas for the final successful history shape and explicit `native-unavailable` failure. Keep the explicit failure distinct from a successful installed qualification and from a generic wrong-operation reply. The standalone `build-report-mcp-e2e.py <stable-repo>` can run under the same reservation as a separate schema baseline without a live task plan.
