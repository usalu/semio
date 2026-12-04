"""🧪 Exercise only named entity tests in a private, dependency-free Go module."""

import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

candidate = Path(sys.argv[1]).resolve(strict=True)
generated = Path(__file__).resolve().parent / "🗑️generated"


def put(root, name, text):
    path = root / name
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8")


with tempfile.TemporaryDirectory(prefix="uri-", dir=generated) as folder:
    root = Path(folder)
    put(root, "go/README.md", "---\nname: demo\nkind: user\n---\n")
    put(root, "go/engine/go.mod", "module example.test/selection\n\ngo 1.25\n")
    put(root, "go/engine/decoy_test.go", 'package engine\nimport "testing"\nfunc TestUnselected(t *testing.T) { t.Fatal("UNSCOPED-DECOY") }\n')
    put(root, "go/engine/s/d/a_test.go", '''package scope
import "testing"

// #region 🔖️Alpha.go
func TestAlpha(t *testing.T) { t.Log("EXACT-NESTED-ALPHA") }
// #endregion 🔖️Alpha.go
func TestBeta(t *testing.T) { t.Log("EXACT-NESTED-BETA") }
''')
    environment = dict(os.environ, GOWORK="off", GOTOOLCHAIN="local", GOPROXY="off", GOSUMDB="off")
    for language, uri, arguments, marker in [
        ("en", "repo://f/go/engine/s/d/a_test.go", "-run . ./s/d/...", "EXACT-NESTED-ALPHA"),
        ("de", "repo://p/u/@demo/b/l/engine/f/s/d/a_test.go/s/Alpha.go", "-run ^(TestAlpha)$ ./...", "EXACT-NESTED-ALPHA"),
        ("en", "repo://f/go/engine/s/d/a_test.go/d/🧪/testbeta", "-run ^TestBeta$ ./...", "EXACT-NESTED-BETA"),
    ]:
        call = subprocess.run([candidate, "--repo", root, f"--lang={language}", "test", "--", uri], cwd=root, env=environment, capture_output=True, text=True, timeout=30)
        print(json.dumps({"uri": uri, "exit": call.returncode, "stdout": call.stdout, "stderr": call.stderr}, ensure_ascii=False), flush=True)
        assert call.returncode == 0, (call.stdout, call.stderr)
        assert arguments in call.stdout and marker in call.stdout
        assert "UNSCOPED-DECOY" not in call.stdout + call.stderr
        if "-run . " not in arguments:
            assert ("EXACT-NESTED-ALPHA" if marker.endswith("BETA") else "EXACT-NESTED-BETA") not in call.stdout
