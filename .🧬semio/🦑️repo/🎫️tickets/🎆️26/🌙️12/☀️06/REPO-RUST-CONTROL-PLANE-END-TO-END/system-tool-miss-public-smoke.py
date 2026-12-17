"""🧪 Exercise the held frontend's native missing-tool response in English and German."""
from argparse import ArgumentParser
import hashlib
import json
import mmap
import os
from pathlib import Path
import platform
import shutil
import stat
import subprocess
import sys
import tempfile

parser = ArgumentParser()
parser.add_argument("frontend", type=Path)
parser.add_argument("bun", type=Path, help="already installed Bun executable with its adjacent launcher receipt")
parser.add_argument("--sha256", required=True, help="digest of the exact held frontend")
parser.add_argument("--repo", type=Path, default=Path.cwd())
args = parser.parse_args()
binary = args.frontend.resolve(strict=True)
bun = args.bun.resolve(strict=True)
repository = args.repo.resolve(strict=True)
with binary.open("rb") as stream:
    assert hashlib.file_digest(stream, "sha256").hexdigest() == args.sha256, "held frontend digest differs"
    with mmap.mmap(stream.fileno(), 0, access=mmap.ACCESS_READ) as image:
        assert image.find(b"tools.exec.native-missing") >= 0, "held frontend predates the native refusal"

process = repository / "🧰️framework/🔨️modules/🏃️process"
tools = json.loads((process / "🧰️tools/🔣️.json").read_text(encoding="utf-8"))
faults = json.loads((process / "📖️texts/🔣️.json").read_text(encoding="utf-8"))
launcher = repository / "🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/🗂️registry/🔣️.json"
runtime = json.loads(launcher.read_text(encoding="utf-8"))["runtimes"]["bun"]
entry, = (row for row in tools["tools"] if row["id"] == "cxx")
locator, = (row for row in entry["locate"] if row["kind"] == "path")
override, = (row["name"] for row in entry["locate"] if row["kind"] == "environment")
assert not locator["directories"] and len(entry["locate"]) == 2, "cxx must use only controlled locators"
assert sys.platform in entry["platforms"] and entry["capacity"]["mode"] == "inherit"
receipt_path = bun.parent / ".toolchain.json"
receipt = json.loads(receipt_path.read_text(encoding="utf-8"))
archive = receipt["archive"]
machine = platform.machine().lower()
architecture = {"x86_64": "x64", "amd64": "x64", "aarch64": "arm64", "arm64": "arm64"}[machine]
libc = "musl" if sys.platform == "linux" and any(Path("/lib").glob("ld-musl-*.so.1")) else "gnu"
distribution, = (row for row in runtime["distributions"] if row["platform"] == sys.platform
                 and row["arch"] == architecture and row["libc"] in {"any", libc})
assert archive == distribution["sha256"], "cached Bun is not the selected host distribution"
assert receipt.get("bytes") in (None, 0, bun.stat().st_size)
assert 0 < bun.stat().st_size <= runtime["download"]["maximumExtractedBytes"]
assert os.name == "nt" or (bun.stat().st_mode & stat.S_IXUSR)

generated = Path(__file__).parent / "🗑️generated"
with tempfile.TemporaryDirectory(dir=generated, prefix="sm-") as directory:
    work = Path(directory).resolve()
    empty_path = work / "path"
    empty_path.mkdir()
    cache = work / "r"
    installed = cache / "bun" / archive
    installed.mkdir(parents=True)
    executable = runtime["executable"]["windows" if os.name == "nt" else "unix"]
    destination = installed / executable
    assert len(str(destination).encode("utf-16-le")) // 2 <= 256, "test runtime path exceeds the launcher limit"
    try:
        os.link(bun, destination)
    except OSError:
        shutil.copy2(bun, destination)
    shutil.copyfile(receipt_path, installed / ".toolchain.json")
    suffixes = ("", ".exe", ".cmd", ".bat") if os.name == "nt" else ("",)
    for folder in (binary.parent, destination.parent, empty_path):
        for name in locator["names"]:
            assert not any((folder / (name + suffix)).exists() for suffix in suffixes), f"native locator has a hit in {folder}"

    clean = {"PATH", "PATHEXT", "SEMIO_REPO_PROFILE", "SEMIO_RUNTIME", "SEMIO_RUNTIME_CACHE",
             "SEMIO_RUNTIME_MIRROR", "SEMIO_REPO_SEAL", "SEMIO_KILL_LEDGER", "SEMIO_RUN_DIRECTORY", override}
    env = {key: value for key, value in os.environ.items() if key.upper() not in clean}
    env.update(PATH=str(empty_path), PATHEXT=".EXE;.CMD;.BAT", SEMIO_RUNTIME="bun",
               SEMIO_RUNTIME_CACHE=str(cache), SEMIO_REPO_SEAL="sealed", SEMIO_REPO_PROFILE="json",
               SEMIO_RUN_DIRECTORY=str(work))
    env[override] = str(empty_path / "missing")
    for language in ("en", "de"):
        tried = f"{override}, PATH {entry['commands'][0]}"
        hint = entry["provision"].get("hints", {}).get(sys.platform, entry["provision"]["command"])
        message = tools["messages"]["toolMissing"][language].format(tool=entry["id"], tried=tried, command=hint)
        reference = hashlib.sha256(f"ToolErrorV1\n{message}".encode("utf-8")).hexdigest()[:8]
        expected = faults["messages"]["error.internal"][language].format(message=message, reference=reference)
        result = subprocess.run(
            [binary, "--repo", repository, f"--language={language}", "tools", "exec", "--light", "cxx", "--", "--version"],
            cwd=repository, env=env, capture_output=True, encoding="utf-8", timeout=20,
        )
        lines = result.stderr.splitlines()
        assert result.returncode == 1 and not result.stdout and lines.count(expected) == 1, (language, result)
        profile, = (json.loads(line) for line in lines if line.startswith("{") and '"rows"' in line)
        phases = {row["phase"]: row.get("detail") for row in profile["rows"]}
        assert phases.get("tools.exec.native-missing") == "c++" and phases.get("cli.native.served") == "tools", phases
        assert not any(phase.startswith(("spawn.", "runtime.setup", "runtime.install", "runtime.provision",
                                         "cli.script", "cli.retained", "implementation.")) for phase in phases), phases
        assert all(not line.startswith("[implementation]") for line in lines), result.stderr
        print(f"{language}: native exit 1, exact diagnostic and no child or setup phases")
