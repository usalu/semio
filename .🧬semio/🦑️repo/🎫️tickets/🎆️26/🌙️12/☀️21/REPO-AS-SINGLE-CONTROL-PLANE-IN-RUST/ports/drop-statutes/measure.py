"""📏️ Counts the findings of the Go statute engine over a list of files, as it stands or with the patched copies of `go.py --overlay`.

Usage: python3 -I measure.py <NUL-separated file list> <output json> [overlay directory]. Run it through `one-at-a-time.sh`."""

import json
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = next(p for p in Path(__file__).resolve().parents if (p / "🧰️framework").is_dir())
BASE = "🧰️framework/🛍️products/🦑️repo/🔨️modules/"
STATUTES = BASE + "📜️statutes/📦️packages/🐹️go"
SOURCE = (Path(__file__).parent / "go.py").read_text(encoding="utf-8")
space = {"json": json, "os": os, "shutil": shutil, "subprocess": subprocess, "Path": Path, "REPOSITORY": ROOT, "BASE": BASE, "fail": lambda name, what: sys.exit(f"{name}: {what}")}
exec(SOURCE[SOURCE.index("def go_plan"):SOURCE.index("def golden")], space)

HARNESS = '''package statutes

import (
	"encoding/json"
	"fmt"
	"os"
	"path/filepath"
	"strings"
	"testing"

	workspace "github.com/usalu/semio/repo/workspace"
)

func TestMeasureStatutes(t *testing.T) {
	workspace.SetRootDir(t.TempDir())
	list, err := os.ReadFile(os.Getenv("MEASURE_LIST"))
	if err != nil {
		t.Fatal(err)
	}
	counts, files, large := map[string]int{}, 0, 0
	places := []string{}
	for index, name := range strings.Split(strings.TrimRight(string(list), "\\x00"), "\\x00") {
		path := filepath.Join(os.Getenv("MEASURE_ROOT"), name)
		info, err := os.Lstat(path)
		if err != nil || !info.Mode().IsRegular() {
			continue
		}
		if info.Size() > 4<<20 {
			large++
			continue
		}
		content, err := os.ReadFile(path)
		if err != nil {
			continue
		}
		files++
		for _, breach := range Analyze(NewSourceSet([]SourceFile{{Path: name, Content: string(content)}})) {
			counts[string(breach.Kind)]++
			if string(breach.Kind) == "code/definition/missing-emoji" {
				places = append(places, fmt.Sprintf("%s:%d", name, breach.Line))
			}
		}
		if index%5000 == 0 {
			fmt.Fprintln(os.Stderr, "files", index)
		}
	}
	data, err := json.MarshalIndent(map[string]any{"files": files, "overFourMegabytes": large, "counts": counts, "missingEmoji": places}, "", " ")
	if err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(os.Getenv("MEASURE_OUTPUT"), data, 0o644); err != nil {
		t.Fatal(err)
	}
}
'''

listed, output = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve()
overlay = Path(sys.argv[3]).resolve() if len(sys.argv) > 3 else None
with tempfile.TemporaryDirectory() as folder:
    folder = Path(folder)
    replace = {}
    for virtual, real in space["go_plan"]("📜️statutes/📦️packages/🐹️go")["sourceReplacements"].items():
        patched = overlay / Path(real).relative_to(ROOT) if overlay else None
        replace[virtual] = str(patched) if patched and patched.exists() else real
    (folder / "harness.go").write_text(HARNESS, encoding="utf-8")
    replace[str(ROOT / STATUTES / "zz_measure_statutes_test.go")] = str(folder / "harness.go")
    (folder / "overlay.json").write_text(json.dumps({"Replace": replace}), encoding="utf-8")
    environment = dict(os.environ, GOPROXY="off", GOTOOLCHAIN="local", GOSUMDB="off", GOFLAGS="", GOMAXPROCS="2", GOMEMLIMIT="700MiB", MEASURE_LIST=str(listed), MEASURE_ROOT=str(ROOT), MEASURE_OUTPUT=str(output))
    done = subprocess.run(["go", "test", "-count=1", "-p=2", "-buildvcs=false", "-timeout=90m", "-overlay", str(folder / "overlay.json"), "-run", "^TestMeasureStatutes$", "."], cwd=ROOT / STATUTES, env=environment)
raise SystemExit(done.returncode)
