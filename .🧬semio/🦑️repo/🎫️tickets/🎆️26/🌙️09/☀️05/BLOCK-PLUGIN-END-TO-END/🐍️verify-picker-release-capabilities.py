"""🪪️ Checks the staged Pages capability gate against the neutral Ajv fixture."""

import json
from pathlib import Path
import subprocess

ticket = Path(__file__).resolve().parent
patch = ticket / "picker-published-preflight.stage.patch"
subprocess.run(["repo", "tools", "exec", "--light", "git", "--", "apply", "--check", str(patch)], check=True)
from runpy import run_path

verify = run_path(str(ticket / "🐍️verify-next-block-release.py"))["verify_block_picker_capability"]
tables = ("pickerCustodyReceipts", "pickerPublishedReceipts")
cases = ticket / "picker-release-capabilities.cases.json"
schema = ticket / "picker-release-capabilities.schema.json"
for row in json.loads(cases.read_text()):
    try:
        for table in tables:
            verify(row["descriptor"], table)
    except ValueError:
        assert not row["valid"], row["name"]
    else:
        assert row["valid"], row["name"]
subprocess.run([
    "repo", "tools", "exec", "--light", "bun", "--", "-e",
    """import Ajv from "ajv"; import { strictEqual } from "node:assert";
const validate = new Ajv({ strict: true }).compile(await Bun.file(process.argv[1]).json());
const cases = await Bun.file(process.argv[2]).json();
for (const row of cases) strictEqual(validate(row.descriptor), row.valid, row.name);
console.log("Passed", cases.length, "staged descriptor and independent Ajv vectors");""",
    str(schema), str(cases),
], check=True)
