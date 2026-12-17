"""Check task planning discovery and prevent callers from overriding dry-run."""

import json
from pathlib import Path
import subprocess
import sys


def main():
    binary = sys.argv[1]
    fixture = json.loads((Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🔌️mcp/🧪️tests/🧫️fixtures") / "build-plan-tool.json").read_text(encoding="utf-8"))
    messages = [
        {"jsonrpc": "2.0", "id": 0, "method": "initialize",
         "params": {"protocolVersion": "2025-11-25", "capabilities": {},
                    "clientInfo": {"name": "build-plan-probe", "version": "1"}}},
        {"jsonrpc": "2.0", "method": "notifications/initialized", "params": {}},
        {"jsonrpc": "2.0", "id": 1, "method": "tools/list", "params": {}},
        {"jsonrpc": "2.0", "id": 2, "method": "tools/call",
         "params": {"name": fixture["toolName"], "arguments": {"target": fixture["target"], "dry_run": False}}},
    ]
    fixture_runner = "--fixture-runner" in sys.argv[2:]
    if fixture_runner:
        for index, target in enumerate([fixture["target"], "fixture:failure", "fixture:malformed"], 3):
            messages.append({"jsonrpc": "2.0", "id": index, "method": "tools/call",
                             "params": {"name": fixture["toolName"], "arguments": {"target": target}}})
    reply = subprocess.run(
        [binary, f"--repo={Path.cwd()}", "mcp", "--language=en"],
        input="".join(json.dumps(message) + "\n" for message in messages),
        capture_output=True,
        encoding="utf-8",
        timeout=30,
        check=True,
    )
    responses = {message["id"]: message for message in map(json.loads, reply.stdout.splitlines()) if "id" in message}
    plan = next((tool for tool in responses[1]["result"]["tools"] if tool["name"] == fixture["toolName"]), None)
    assert plan, "the typed planning tool is missing from tools/list"
    assert plan["annotations"]["readOnlyHint"]
    assert "dry_run" not in plan["inputSchema"]["properties"]
    assert "error" in responses[2] or responses[2]["result"].get("isError"), responses[2]
    schema = plan["outputSchema"]
    assert schema["properties"]["data"]["$ref"] == "#/definitions/DryRunPlan", schema
    assert "data" not in schema["required"], schema
    if fixture_runner:
        success = responses[3]["result"]["structuredContent"]
        assert success["ok"] and success["exitCode"] == 0, success
        assert success["command"] == ["repo", *fixture["expectedArgv"]], success
        assert success["data"] == fixture["dataCases"][0]["data"], success
        failure = responses[4]["result"]["structuredContent"]
        assert not failure["ok"] and failure["exitCode"] == 1, failure
        assert "data" not in failure and "planned fixture failure" in failure["stdout"], failure
        malformed = responses[5]["result"]["structuredContent"]
        assert responses[5]["result"].get("isError") and not malformed["ok"], malformed
        assert malformed["exitCode"] == 0 and "data" not in malformed, malformed
        assert json.loads(malformed["stdout"]) == fixture["dataCases"][-1]["data"], malformed
    print(json.dumps(schema))


if __name__ == "__main__":
    main()
