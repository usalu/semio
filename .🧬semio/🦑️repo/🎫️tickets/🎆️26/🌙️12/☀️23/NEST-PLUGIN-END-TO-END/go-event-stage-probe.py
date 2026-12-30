"""Run exact current Go recovery sources in a temporary ASCII Go package."""

from pathlib import Path
from shutil import copyfile
from subprocess import run
from tempfile import TemporaryDirectory
import sys

ticket = Path(__file__).parent.resolve()
root = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules")
events = root / "📡️events"
source = events / "📦️packages/🐹️go"
cli = root / "💻️client/⌨️cli/internal/eventstore"
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
try:
    with TemporaryDirectory(prefix="stage-", dir=generated) as directory:
        workspace = Path(directory).resolve()
        modes = sys.argv[1:] or ["cli", "events"]
        for mode in modes:
            if mode == "cli":
                package = workspace / "cli"
                module = "example.invalid/cli-eventstore-probe"
                sources = [(cli / "🐹️.go", "store.go"), (cli / "🧪️tests/🗄️staged-append-recovery/🐹️.go", "stage_test.go")]
            else:
                package = workspace / "packages" / "events"
                module = "github.com/usalu/semio/repo/events"
                dirs = ["", "📤️emit", "🏛️core", "🗄️store", "🗄️store/🐚️unix-host", "📦️export", "🌨️payloads"]
                sources = [(source / folder / "🐹️.go", f"source{index}.go") for index, folder in enumerate(dirs)]
                sources.append((events / "🧪️tests/🔬️unit/🐹️.go", "stage_test.go"))
                fixtures = workspace / "🧪️tests" / "🧫️fixtures"
                fixtures.mkdir(parents=True)
                for fixture in (events / "🧪️tests/🧫️fixtures").glob("*.json"):
                    copyfile(fixture, fixtures / fixture.name)
            package.mkdir(parents=True)
            (package / "go.mod").write_text(f"module {module}\n\ngo 1.25\n")
            (package / "go.work").write_text("go 1.25\n\nuse .\n")
            for path, target in sources:
                copyfile(path, package / target)
            run(["repo", "tools", "exec", "--light", "go", "--", "-C", str(package), "test", "-run", "Test(StagedAppendRecovery|SupersededStageRecovery)", "-count=1", "-v"], check=True)
finally:
    if not any(generated.iterdir()):
        generated.rmdir()
