"""📊 Run the shared table layout regressions using the repository's UI test configuration."""
import json
import os
from pathlib import Path
import subprocess

root = Path.cwd()
ui = root / "🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react"
output = Path(__file__).resolve().parent / "🗑️generated"
runner = root / "node_modules/vitest/vitest.mjs"
policy = dict(version=1, cwd=str(ui / "📦️packages/🟦️typescript"), toolPath=str(runner), runtime="node", coverageRuntime="node", cacheRoot=str(output / "cache"), coverageDirectory=str(output / "coverage"), budgetMs=30000)
subprocess.run(["node", str(runner), "run", "--config", str(ui / "🧪️tests/🎚️config/🟦️.ts"), "row-seams", "--maxWorkers", "1", "--reporter=dot"], env={**os.environ, "SEMIO_VITEST_POLICY": json.dumps(policy)}, check=True)
