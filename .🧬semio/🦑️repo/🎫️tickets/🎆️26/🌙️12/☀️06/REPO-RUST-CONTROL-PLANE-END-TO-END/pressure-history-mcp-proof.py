"""Verify the opt-in discovery and exact native capacity history MCP response."""

import json
import subprocess


def verify(binary, scratch, fixture_path, vectors, schema, environment):
    fixture = json.loads(fixture_path.read_bytes())
    allowed = [row for row in vectors if row["valid"]]
    writable = {"SEMIO_PRESSURE_HISTORY_MCP_FIXTURE": str(fixture_path)}

    def exchange(mode, calls):
        messages = [
            {"id": 0, "method": "initialize", "params": {"protocolVersion": "2025-11-25",
             "capabilities": {}, "clientInfo": {"name": "history", "version": "1"}}},
            {"method": "notifications/initialized", "params": {}},
            {"id": 1, "method": "tools/list", "params": {}},
        ]
        messages.extend({"id": index, "method": "tools/call",
                         "params": {"name": fixture["tool"], "arguments": row["arguments"]}}
                        for index, row in enumerate(calls, 2))
        output = subprocess.run([binary], cwd=scratch,
                                env=dict(environment, **writable, SEMIO_PRESSURE_HISTORY_FIXTURE_MODE=mode),
                                input="".join(json.dumps({"jsonrpc": "2.0", **row}) + "\n" for row in messages),
                                encoding="utf-8", capture_output=True, timeout=15, check=True)
        return {row["id"]: row for row in map(json.loads, output.stdout.splitlines()) if "id" in row}

    observed = exchange("history", vectors)
    tool, = (tool for tool in observed[1]["result"]["tools"] if tool["name"] == fixture["tool"])
    assert tool["annotations"]["readOnlyHint"]
    assert tool["inputSchema"]["properties"]["pressure_history"]["type"] == "boolean"
    assert "json" not in tool["inputSchema"]["properties"]
    samples = {"history": [], "unavailable": []}
    for index, row in enumerate(vectors, 2):
        reply = observed[index]
        if not row["valid"]:
            assert reply.get("result", {}).get("isError") or "error" in reply, reply
            continue
        result = reply["result"]["structuredContent"]
        history = row["arguments"].get("pressure_history", False)
        assert result["ok"] and result["command"] == ["repo", *row["argv"]], result
        assert result["stdout"] == "" and result["data"] == fixture["history" if history else "ordinary"], result
        if history:
            samples["history"].append(result["data"])

    opt_in, = (row for row in allowed if row["arguments"].get("pressure_history") is True)
    for mode in ("native-unavailable", "wrong-operation", "partial", "extra-field"):
        reply = exchange(mode, [opt_in])[2]["result"]
        result = reply["structuredContent"]
        assert reply["isError"] and not result["ok"] and result["stdout"] == "", result
        assert result["command"] == ["repo", "capacity", "status", "--pressure-history"], result
        assert result["data"] == fixture["unavailable"], result
        samples["unavailable"].append(result["data"])

    transcript = scratch / "pressure-history.json"
    transcript.write_text(json.dumps({"tool": tool, "vectors": vectors, **samples}))
    subprocess.run(["node", "-e", """
        const assert=require('node:assert/strict');
        const read=path=>JSON.parse(require('node:fs').readFileSync(path));
        const authored=read(process.argv[1]), observed=read(process.argv[2]);
        const ajv=new (require('ajv'))({strict:false});
        const input=ajv.compile(observed.tool.inputSchema);
        const history=ajv.compile({definitions:authored.definitions,$ref:'#/definitions/PressureHistory'});
        const unavailable=ajv.compile({definitions:authored.definitions,$ref:'#/definitions/PressureHistoryUnavailable'});
        for(const row of observed.vectors) assert.equal(input(row.arguments),row.valid,row.id);
        for(const row of observed.history) assert(history(row));
        for(const row of observed.unavailable) assert(unavailable(row));
        console.log('Ajv verified opt-in discovery and both closed native pressure history states');
    """, schema, transcript], env=environment, check=True)
