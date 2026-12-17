"""Link a smoke test to the exact MCP archive emitted by the release build."""

import json
from pathlib import Path
import subprocess
import sys
import tempfile


def main():
    archive = Path(sys.argv[1]).resolve(strict=True)
    metadata = archive.with_suffix(".rmeta")
    dependencies = json.loads(metadata.with_suffix(".rmeta.semio-deps").read_text(encoding="utf-8"))
    crate_names = {f"lib{name}" for name, _ in dependencies["dependencies"]}
    lane = archive.parents[3]
    paths = sorted({
        entry.parent
        for directory in lane.glob("*/*/out")
        for entry in directory.iterdir()
        if entry.stem in crate_names and entry.suffix in {".rmeta", ".rlib", ".dylib", ".so", ".dll"}
    })
    root = Path(__file__).parent
    staging = root / "🗑️generated"
    staging.mkdir(exist_ok=True)
    modules = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules")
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
    with tempfile.TemporaryDirectory(dir=staging, prefix="mcp-shim-") as directory:
        stage = Path(directory)
        for artifact in (archive, metadata):
            (stage / artifact.name).symlink_to(artifact)
        binary = stage / "mcp-schema-smoke"
        subprocess.run(
            ["repo", "capacity", "run", "--memory=256", "--language=en", "--",
             "repo", "tools", "exec", "--light", "rustc", "--", "--edition=2021", "-C", "opt-level=1",
             "--extern", "semio_framework_repo_mcp", "-L", str(stage),
             *[argument for path in paths for argument in ("-L", str(path))],
             str(root / "build-report-mcp-shim.rs"), "-o", str(binary)],
            check=True,
        )
        reply = subprocess.run(
            [str(binary)], input="".join(json.dumps(message) + "\n" for message in messages),
            capture_output=True, encoding="utf-8", timeout=15, check=True,
        )
        replies = [json.loads(line) for line in reply.stdout.splitlines()]
        results = {message["id"]: message for message in replies if "id" in message}
        uri = fixture["read"]["params"]["uri"]
        listing = results[fixture["list"]["id"]]["result"]["resources"]
        resource = next(entry for entry in listing if entry["uri"] == uri)
        assert resource["mimeType"] == fixture["mimeType"], resource
        document, = results[fixture["read"]["id"]]["result"]["contents"]
        assert document["uri"] == uri and document["mimeType"] == fixture["mimeType"], document
        assert json.loads(document["text"]) == authored
    print("Compiled repo MCP archive lists and serves the authored build report schema.")


if __name__ == "__main__":
    main()
