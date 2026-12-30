import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import stat
from tempfile import TemporaryDirectory

PLANS = {
    "global-id-index": (
        "ifc-global-id-index-plan.json",
        "2b6ebf2ceef112bbc0cd8f909fd14794b2deea3a29d329031dd1b378895d96d0",
        "ifc-global-id-index.patch",
        "a1338530c96a299f5f5045b4e6a61a22770f3bd384259cb346886dcf3e47937a",
        1,
    ),
    "measurement-notice": (
        "ifc-measure-notice-plan.json",
        "ed5f1fe9d3cc7bfb8f4673b412265603c1235dd19691304a9f1a64b02c0c2ec9",
        "ifc-measure-notice.patch",
        "ad33dc2be53dcaa61fbd641792126a46a819d37efff50e72a51dd9278df80acc",
        1,
    ),
    "isolation-camera": (
        "ifc-isolation-camera-plan.json",
        "b17279015bae165ead84e461f6d059630e6569091d4f5e8cf4cdc96dbf3d8a78",
        "ifc-isolation-camera.patch",
        "0d52e00e3dfb453e6b7d689808105e3a6a560c05518f38984f52e1fae682a2d3",
        1,
    ),
    "measurement-contexts": (
        "ifc-context-measurement-plan.json",
        "e8ed6e8eaec7e67914678d8d58f536fe271caa035d32c6eb51f6a98ccadd818a",
        "ifc-context-measurement.patch",
        "c9687185d0aba629e07d5fc94760c675bf28e27a0349975db02d335643770bcf",
        1,
    ),
    "section-focus": (
        "ifc-section-focus-v2-final-plan.json",
        "ead2ea128752448cae68fce944524a486bf732ee39aebd150bd02267fefe688f",
        "ifc-section-focus-v2-composed.patch",
        "46cef7ab4011150939c0d5bf56efbaa8e126cfaff278956b1f64e1a7c02e50c8",
        1,
    ),
    "unsaved-unload": (
        "ifc-unsaved-unload-plan.json",
        "52154048067a3989bd5d3ef178d11ea57b97c0fc0b0b81be78995ef7ec79116b",
        "ifc-unsaved-unload.patch",
        "b261d9b54e7596a703b5330ea9dfeeba7e8e9cca07e93b9f41ff1882734c19c5",
        1,
    ),
    "length-unit-retirement": (
        "ifc-length-unit-retirement-plan.json",
        "fa662c6cf631807d5d77a2741f9c3f9074d942ad0fe85a0d7456b6fef7b766e9",
        "ifc-length-unit-retirement.patch",
        "410e545910e1df9939e58c45877295838702d53b770d88d4c17146e4beb12aa6",
        2,
    ),
    "replacement-guard": (
        "ifc-replacement-guard-v2-final-plan.json",
        "63ac216008741eb09a2a05d0af47b2ec9582ab9faff0f7bc6db8b24f21f9d15f",
        "ifc-replacement-guard-v2-composed.patch",
        "b27d406e0b5a956a289a3b9b8cdef40ecda8f3d1bedc518ffb75f2e56135d9a7",
        1,
    ),
    "earlier-measurement": (
        "ifc-earlier-measurement-final-plan.json",
        "a40bd802489db3a04936de29d616a8f2355dba35d797be7075d75740a1bd1183",
        "ifc-earlier-measurement-composed.patch",
        "84e12403befc78448946d0f1a1b2314ee49069977f91f08e5ee44f8cae9680bd",
        3,
    ),
    "single-source-worker": (
        "ifc-single-source-worker-final-plan.json",
        "77fa4d9dba752c31994eb21d7b8d0778e291c6f8f798599cd16235781b5f7e7e",
        "ifc-single-source-worker-final.patch",
        "e6ab7cd9b6d9b6e806390dd1c75a8c823482a995814f1d2d916c4985158921d0",
        2,
    ),
    "ifc4x3-long-name": (
        "ifc4x3-long-name-final-plan.json",
        "4cb812ce7c3c477942d1b7ca9394909aa02e434d07c1196df9f9b1e310750db2",
        "ifc4x3-long-name-final.patch",
        "f18a0d8f16498d47c60659e0079f9521fab86ca62e95798aec5ba82c1725f3e9",
        1,
    ),
    "project-long-name": (
        "ifc-project-long-name-final-plan.json",
        "ebd5eb54d6b6229632220aac85bf51fb1c79d8492c4c173fdc798a81b16fe93c",
        "ifc-project-long-name-final.patch",
        "3448915a5b4e21f86f99e3e1eacf20ac6a75d9b1e684c0011055feb299e5aa0e",
        3,
    ),
    "worker-bootstrap": (
        "ifc-worker-bootstrap-final-plan.json",
        "3e45f92cd610d1d29363a3886f509d9d2bcee9513a451d1b944be6a4ee76f1ec",
        "ifc-worker-bootstrap-composed.patch",
        "44796ac966cf0ec77a193a3dfe3845e827474c0ad8f83adf484cefa3a02e3dff",
        3,
    ),
    "earlier-long-name": (
        "ifc-earlier-long-name-final-plan.json",
        "bde04bb110af8860b9ec5c2242e9348068e46eacac0c022e81a07f0b178913a7",
        "ifc-earlier-long-name-composed.patch",
        "04ba53f75a98884cb0bef3663fba57ae981d878139a9f18abddec8b7158d90c8",
        6,
    ),
    "earlier-tag-name": (
        "ifc-earlier-tag-name-final-plan.json",
        "32868f892bd534feb137c4bb0128772519afa1bfd7ca222b4343c4328158f1c6",
        "ifc-earlier-tag-name-composed.patch",
        "3b5d56a701a99107ec2ad1772a76f8bc4928eda55eb70e345f9739f32aebaa5d",
        6,
    ),
    "early-worker-utf8": (
        "ifc-early-worker-utf8-final-plan.json",
        "cebfee17acda93a72da783f38038bfd9ca1a3c630db7329ae7881d112c01e828",
        "ifc-early-worker-utf8-composed.patch",
        "efa86649aea85e6a2e0ac9a28241bb34cf0546562cee2d727a44106380f359f6",
        4,
    ),
    "edition-probe-v2": (
        "ifc-edition-probe-v2-plan.json",
        "323b2b57407f2c9c363dbf62288879eab74e015ee169d9d9739c1bdcc819700f",
        "ifc-edition-probe-v2-composed.patch",
        "640ca13565885d0dcfb736f8584f77137c8c7a88f43326687d81f4e9c7efef39",
        3,
    ),
    "description-zip-v4": (
        "ifc-description-zip-v4-final-plan.json",
        "f233bdd9b0424a7e38f765ef14fd3a1ccb7b9f7f12addd6fa7491e51e422fdf9",
        "ifc-description-zip-v4-composed.patch",
        "35e69916ab8af79d065da64887f98bbf1d9af0f24ce753531274945883a6979d",
        7,
    ),
    "object-type-v1": (
        "ifc-object-type-v1-plan.json",
        "86c53a579ed02a6f4654e440e9bfea47688484f5803a3ce990c1604afd6c6979",
        "ifc-object-type-v1-composed.patch",
        "77ea697f320af1ddac2e13cde2c623ffbb0202e6ebc64cce78e76d6fbc520ace",
        6,
    ),
}
HUNK = re.compile(r"@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@")


def sha(data):
    return hashlib.sha256(data).hexdigest()


def require(condition, detail):
    if not condition:
        raise ValueError(detail)


def changes_for(patch):
    changes = {}
    leading, *sections = patch.split("===================================================================\n")
    require(not leading, "Unexpected patch preamble")
    for section in sections:
        lines = iter(section.splitlines(keepends=True))
        line = next(lines)
        require(line.startswith("--- a/"), "Expected an original path")
        name = line.removeprefix("--- a/").rstrip("\t\r\n")
        require(next(lines).rstrip("\t\r\n") == "+++ b/" + name, "Patch path mismatch")
        require(name not in changes, "Duplicate patch path")
        hunks = []
        for line in lines:
            if line.startswith("@@"):
                match = HUNK.match(line)
                require(match is not None, "Invalid hunk header")
                start, old_count, _, new_count = match.groups()
                before_count = int(old_count if old_count is not None else "1")
                after_count = int(new_count if new_count is not None else "1")
                old, new = [], []
                while len(old) < before_count or len(new) < after_count:
                    row = next(lines)
                    mark, content = row[0], row[1:]
                    require(mark in (" ", "-", "+"), "Unsupported patch row")
                    if mark != "+":
                        old.append(content)
                    if mark != "-":
                        new.append(content)
                require(len(old) == before_count and len(new) == after_count, "Hunk size mismatch")
                offset = int(start) if before_count == 0 else int(start) - 1
                hunks.append((offset, old, new))
                continue
            raise ValueError("Unexpected patch record")
        require(bool(hunks), "File without a hunk")
        changes[name] = hunks
    return changes


def replace_hunks(original, hunks):
    lines = original.splitlines(keepends=True)
    output, end = [], 0
    for start, old, new in hunks:
        require(start >= end and lines[start : start + len(old)] == old, "Patch context changed")
        output.extend(lines[end:start])
        output.extend(new)
        end = start + len(old)
    output.extend(lines[end:])
    return "".join(output).encode("utf-8")


parser = argparse.ArgumentParser()
parser.add_argument("--apply", action="store_true")
parser.add_argument("--plan", choices=PLANS, default="description-zip-v4")
args = parser.parse_args()
apply = args.apply
plan_name, plan_sha, patch_name, patch_sha, roster_size = PLANS[args.plan]
ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
root = Path.cwd().resolve()
raw_plan = (generated / plan_name).read_bytes()
raw_patch = (generated / patch_name).read_bytes()
require(sha(raw_plan) == plan_sha and sha(raw_patch) == patch_sha, "Plan or patch pin changed")
plan = json.loads(raw_plan)
require(plan["version"] == 1, "Unsupported plan")
changes = changes_for(raw_patch.decode("utf-8"))
require(len(plan["changes"]) == len(changes) == roster_size, "Unexpected source roster")
for tool in plan["tools"]:
    name = tool["file"]
    require(Path(name).name == name and sha((ticket / name).read_bytes()) == tool["sha256"], "Tool pin changed")

prepared = []
for row in plan["changes"]:
    name = row["file"]
    path = root / name
    require(path.resolve() == path and root in path.parents and len(str(path)) <= 256, "Unsafe source path")
    require(stat.S_ISREG(path.lstat().st_mode), "Expected a regular source file")
    original = path.read_bytes()
    require(sha(original) == row["from"], "Source preimage changed for " + name)
    updated = replace_hunks(original.decode("utf-8"), changes.pop(name))
    require(len(updated) == row["bytes"] and sha(updated) == row["to"], "Source postimage changed for " + name)
    prepared.append((row, path, updated, stat.S_IMODE(path.stat().st_mode)))
require(not changes, "The patch contains an undeclared file")

if apply:
    with TemporaryDirectory(prefix="ifc-source-", dir=generated) as scratch:
        replacements = []
        for index, (row, path, body, mode) in enumerate(prepared):
            stage = Path(scratch) / str(index)
            stage.write_bytes(body)
            stage.chmod(mode)
            replacements.append((row, path, stage))
        for row, path, _ in replacements:
            require(sha(path.read_bytes()) == row["from"], "Source changed after preflight")
        for row, path, stage in replacements:
            require(path.resolve() == path and sha(path.read_bytes()) == row["from"], "Source changed before write")
            os.replace(stage, path)
            print("installed " + row["file"], flush=True)
        for row, path, _ in replacements:
            require(sha(path.read_bytes()) == row["to"], "Final source bytes changed")
print(json.dumps({"mode": "applied" if apply else "checked", "files": len(prepared), "plan": plan_sha}))
