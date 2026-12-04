"""🧪 Exercise graph ownership and regeneration through the Cargo ingress."""

import json
import os
from pathlib import Path
import subprocess
import shutil
import sys
import tempfile
import unittest
import uuid

T = Path(__file__).resolve().parent
OPTIONS = ["--locked", "--target", "wasm32-wasip2", "--profile", "wasm-prototype"]
ROOT = "semio_s_plugin_process_robotic_component"
GRAPH = {"version": 1, "roots": [0], "units": [{"platform": "wasm32-wasip2", "mode": "build", "target": {"name": ROOT, "kind": ["cdylib"]}, "dependencies": []}]}


class ReceiptCases:
    def setUp(self):
        (T / "🗑️generated").mkdir(exist_ok=True)
        self.tmp = tempfile.TemporaryDirectory(dir=T / "🗑️generated")
        self.root = Path(self.tmp.name)
        self.workspace = self.root / "🤖️robotic/🧩️component/📦️packages/🦀️rust"
        self.workspace.mkdir(parents=True)
        self.home = self.root / "home"
        cargo = self.home / ".cargo/bin/cargo"
        cargo.parent.mkdir(parents=True)
        cargo.write_text('''#!/usr/bin/env python3
import os, pathlib, sys, time
assert pathlib.Path.cwd() == pathlib.Path(os.environ["HUB_CARGO_WORKSPACE"])
if "-vV" in sys.argv:
    print("cargo synthetic 1")
elif "--unit-graph" in sys.argv:
    with open(os.environ["TEST_LOG"], "a") as f: f.write("graph\\n")
    print(pathlib.Path(os.environ["TEST_GRAPH"]).read_text())
else:
    with open(os.environ["TEST_LOG"], "a") as f: f.write("build\\n")
    p = pathlib.Path(os.environ["CARGO_TARGET_DIR"]) / "wasm32-wasip2/wasm-prototype/semio_s_plugin_process_robotic_component.wasm"
    p.write_text("wasm")
    os.utime(p, (time.time()+2, time.time()+2))
''')
        cargo.chmod(0o755)
        rustc = self.root / "rustc"
        rustc.write_text('#!/bin/sh\necho "rustc synthetic 1"\n')
        rustc.chmod(0o755)
        self.tag = "receipt-test-" + uuid.uuid4().hex[:12]
        self.graph = T / "🗑️generated" / (self.tag + "-locked-unit-graph-process-extension-robotic.json")
        self.receipt = self.graph.with_suffix(".receipt.json")
        self.fixture = self.root / "graph.json"
        self.fixture.write_text(json.dumps(GRAPH))
        self.log = self.root / "calls"
        self.env = {**os.environ, "HOME": str(self.home), "USERPROFILE": str(self.home), "HUB_CARGO_WORKSPACE": str(self.workspace),
                    "HUB_CARGO_SOURCE_DIGEST": "sha256:" + "a" * 64, "PROCESS_ACCEPTANCE_SOURCE_TAG": self.tag,
                    "CARGO_TARGET_DIR": str(self.root / "target"), "CARGO_BUILD_RUSTC": str(rustc),
                    "TEST_LOG": str(self.log), "TEST_GRAPH": str(self.fixture), "SEMIO_LANGUAGE": "en"}

    def tearDown(self):
        self.graph.unlink(missing_ok=True)
        self.receipt.unlink(missing_ok=True)
        self.tmp.cleanup()

    def test_receipt_reuse_and_mutations(self):
        result = self.run_cargo("preflight")
        self.assertEqual(result.returncode, 0, result.stderr)
        result = self.run_cargo("build")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.log.read_text().splitlines(), ["graph", "build"])
        self.graph.write_text(self.graph.read_text() + " ")
        self.assertEqual(self.run_cargo("build").returncode, 0)
        self.env["HUB_CARGO_SOURCE_DIGEST"] = "sha256:" + "b" * 64
        self.assertEqual(self.run_cargo("build").returncode, 0)
        self.env["RUSTUP_TOOLCHAIN"] = "another"
        self.assertEqual(self.run_cargo("build").returncode, 0)
        self.assertEqual(self.run_cargo("build", OPTIONS + ["--features", "changed"]).returncode, 0)
        other = self.root / "other/🤖️robotic/🧩️component/📦️packages/🦀️rust"
        other.mkdir(parents=True)
        self.env["HUB_CARGO_WORKSPACE"] = str(other)
        self.assertEqual(self.run_cargo("build").returncode, 0)
        self.env["CARGO_TARGET_WASM32_WASIP2_RUSTFLAGS"] = "--cfg graph_changed"
        self.assertEqual(self.run_cargo("build").returncode, 0)
        self.assertEqual(self.log.read_text().splitlines().count("graph"), 7)

    def test_direct_build_rejects_bad_graph(self):
        self.fixture.write_text(json.dumps({**GRAPH, "roots": []}))
        self.assertNotEqual(self.run_cargo("build").returncode, 0)
        self.assertEqual(self.log.read_text().splitlines(), ["graph"])
        self.assertFalse(self.receipt.exists())


class PortableReceiptTest(ReceiptCases, unittest.TestCase):
    def run_cargo(self, mode, options=OPTIONS):
        runner = r'''
import os, pathlib, runpy, subprocess, sys
from unittest.mock import patch

def command(args, cwd=None, text=False, **kwargs):
    assert pathlib.Path(cwd) == pathlib.Path(os.environ["HUB_CARGO_WORKSPACE"])
    if "-vV" in args:
        result = "cargo synthetic 1\n" if pathlib.Path(args[0]).name == "cargo" else "rustc synthetic 1\n"
    else:
        assert "--unit-graph" in args
        with open(os.environ["TEST_LOG"], "a") as log:
            log.write("graph\n")
        result = pathlib.Path(os.environ["TEST_GRAPH"]).read_text()
    return result if text else result.encode()

script, operation, lane, graph, workspace, digest, *options = sys.argv[1:]
sys.argv = [script, operation, lane, graph, workspace, digest, *options]
with patch.object(subprocess, "check_output", command):
    runpy.run_path(script, run_name="__main__")
'''
        args = [sys.executable, "-B", "-c", runner, str(T / "locked-wasi-receipt.py"),
                "check", "process-extension-robotic", str(self.graph), self.env["HUB_CARGO_WORKSPACE"],
                self.env["HUB_CARGO_SOURCE_DIGEST"], *options]
        result = subprocess.run(args, env=self.env, capture_output=True, text=True)
        if result.returncode:
            args[5] = "publish"
            result = subprocess.run(args, env=self.env, capture_output=True, text=True)
        if mode == "build" and result.returncode == 0:
            with self.log.open("a") as log:
                log.write("build\n")
        return result


@unittest.skipUnless(os.name != "nt" and shutil.which("zsh"), "zsh integration requires zsh")
class ShellReceiptTest(ReceiptCases, unittest.TestCase):
    def run_cargo(self, mode, options=OPTIONS):
        return subprocess.run([shutil.which("zsh"), str(T / "hub-cargo.sh"), mode, *options], env=self.env, capture_output=True, text=True)


if __name__ == "__main__":
    unittest.main()
