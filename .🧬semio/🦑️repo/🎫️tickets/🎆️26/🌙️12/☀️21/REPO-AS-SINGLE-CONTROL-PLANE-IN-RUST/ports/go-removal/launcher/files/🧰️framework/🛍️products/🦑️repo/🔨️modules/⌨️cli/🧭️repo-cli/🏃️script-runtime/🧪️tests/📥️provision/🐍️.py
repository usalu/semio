"""🐍️ Independent oracle of the synthetic runtime archives: the standard ZIP reader finds what each provisioning row relies on."""
import io
import json
import pathlib
import sys
import zipfile

HERE = pathlib.Path(__file__).resolve().parent
CASES = json.loads((HERE / "🔣️.json").read_text(encoding="utf-8"))
MEMBER = CASES["member"].format(stem=CASES["archive"].removesuffix(".zip"), executable="bun")


def read(encoded):
    """📦️ The member names and texts of one hex-encoded archive."""
    with zipfile.ZipFile(io.BytesIO(bytes.fromhex(encoded))) as reader:
        return {name: reader.read(name).decode() for name in reader.namelist()}


expected = {
    "honest": {MEMBER: f"#!/bin/sh\necho {CASES['version']}\n"},
    "member": {"bun-linux-x64/other": f"#!/bin/sh\necho {CASES['version']}\n"},
    "version": {MEMBER: "#!/bin/sh\necho 0.0.1\n"},
}
failed = [name for name, members in expected.items() if read(CASES["mutations"].get(name, CASES["honest"])) != members]
print(json.dumps(failed))
sys.exit(1 if failed else 0)
