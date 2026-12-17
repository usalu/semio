"""Verify the authored build report schema through a built repo MCP binary."""

import json
from pathlib import Path
import subprocess
import sys


def main():
    binary = Path(sys.argv[1]).resolve(strict=True)
    workspace = Path.cwd()
    modules = workspace / "🧰️framework/🛍️products/🦑️repo/🔨️modules"
    fixture = json.loads(
        (modules / "🔌️mcp/🧪️tests/🧫️fixtures/build-report-resource.json").read_text(encoding="utf-8")
    )
    authored = json.loads(
        (modules / "📚️library/🏗️build/🧾️ci-report/🧬️schema/🔣️.json").read_text(encoding="utf-8")
    )
    messages = [
        {"jsonrpc": "2.0", "id": 0, "method": "initialize",
         "params": {"protocolVersion": "2025-11-25", "capabilities": {},
                    "clientInfo": {"name": "build-report-probe", "version": "1"}}},
        {"jsonrpc": "2.0", "method": "notifications/initialized", "params": {}},
        fixture["list"],
        fixture["read"],
    ]
    reply = subprocess.run(
        [str(binary), f"--repo={workspace}", "mcp", "--language=en"],
        input="".join(json.dumps(message) + "\n" for message in messages),
        capture_output=True,
        encoding="utf-8",
        timeout=30,
        check=True,
    )
    responses = [json.loads(line) for line in reply.stdout.splitlines() if line]
    results = {message["id"]: message for message in responses if "id" in message}
    uri = fixture["read"]["params"]["uri"]
    listing = results[fixture["list"]["id"]]["result"]["resources"]
    resource = next(entry for entry in listing if entry["uri"] == uri)
    assert resource["mimeType"] == fixture["mimeType"], resource
    document, = results[fixture["read"]["id"]]["result"]["contents"]
    assert document["uri"] == uri, document
    assert document["mimeType"] == fixture["mimeType"], document
    assert json.loads(document["text"]) == authored
    print("Repo MCP lists and serves the authored build report schema.")


if __name__ == "__main__":
    main()
