"""🧪 Compare real public affected-run admission with the original selector and closed fixture."""
from itertools import product
from pathlib import Path
import json
import os
import subprocess
import sys
from planner_workspace import mutable_candidate, TEST_OWNER

ticket = Path(__file__).resolve().parent
checkout = Path.cwd()
binary = Path(sys.argv[1]).resolve()
bun = Path(sys.argv[2]).resolve()
owner = checkout / TEST_OWNER
cases = json.loads((owner / "🎯️affected/🧪️tests/selection-limit.json").read_bytes())
reference = """const [command, root, ...args] = process.argv.slice(1);
const {runTestFileCliV1} = await import(command);
process.exitCode = await runTestFileCliV1(root,args,process.env,console.log,{directory:root,notice:console.error});"""
for row in cases:
    with mutable_candidate() as root:
        assert root
        directories = []
        for i, size in enumerate(row["sizes"]):
            base = root / TEST_OWNER if row.get("underScan") else root
            directory = base / ("group" + str(i))
            directory.mkdir()
            (directory / "go.mod").write_text("module example.org/testfixture\n")
            for n in range(size):
                (directory / f"case{n}_test.go").write_text("package testfixture\n")
            directories.append(directory.relative_to(root).as_posix())
        modes = [["--dry-run"]] if "selected" in row else [["--dry-run"], []]
        for language, flags in product(("en", "de"), modes):
            args = ["--affected",*flags,"--json","--lang="+language,"--",*directories]
            env = {**os.environ,"SEMIO_LANGUAGE":language,"SEMIO_REPO_PROFILE":"1","SEMIO_SOURCE_SNAPSHOT_MODE":"off"}
            receipt = root / "result.json"
            if "refusedAt" in row:
                receipt.write_bytes(b"previous")
                env["SEMIO_TEST_FILE_RESULT"] = str(receipt)
            ref = subprocess.run([bun,"-e",reference,(owner / "⌨️command/🟦️.ts").as_uri(),root,*args],
                                 cwd=root,env=env,capture_output=True,timeout=30)
            native = subprocess.run([binary,"--repo",root,"test-file",*args],cwd=root,env=env,capture_output=True,timeout=20)
            expected = 0 if "selected" in row else 2
            assert ref.returncode == expected, ref.stderr[-1800:]
            if expected:
                assert not ref.stdout and str(row["refusedAt"]).encode() in ref.stderr and b"64" in ref.stderr
            else:
                assert len(json.loads(ref.stdout)["files"]) == row["selected"]
            assert any(b"\tcli.native.served\t" in line and line.endswith(b"\ttest-file") for line in native.stderr.splitlines()), (row,language,native.stderr[-1500:])
            assert native.returncode == expected and native.stdout == ref.stdout
            stderr = native.stderr.split(b"#repo-profile")[0]
            assert stderr == ref.stderr,(stderr[:400],ref.stderr[:400])
            if "refusedAt" in row:
                assert receipt.read_bytes() == b"previous"
            print(language,flags,row,flush=True)
