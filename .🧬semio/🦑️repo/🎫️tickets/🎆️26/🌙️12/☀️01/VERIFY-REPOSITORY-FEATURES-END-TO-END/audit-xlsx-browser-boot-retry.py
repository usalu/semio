"""🧪 Exercise exactly the browser journey startup retry without opening a browser."""
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

ticket = Path(__file__).resolve().parent
source = (ticket / "xlsx-strict-journey.ts").read_text()
a = source.index("async function bootReplaySession")
b = source.index("const { s, coreUrls } =", a)
with TemporaryDirectory(prefix="boot-law-", dir=ticket / "🗑️generated") as directory:
    path = Path(directory) / "law.ts"
    path.write_text("import { strict as assert } from \"node:assert\";\nimport { EventEmitter } from \"node:events\";\nimport { dirname, basename } from \"node:path\";\nconst replayUrl = new URL(\"http://localhost:6274/\");\nconst path = \"fixture.xlsx\";\nlet outcomes: string[] = [];\nlet sessions = 0;\nlet closed = 0;\nasync function session() {\n  const page = new EventEmitter();\n  const outcome = outcomes[sessions++];\n  return {\n    page,\n    browser: { close: async () => { closed++; } },\n    shot: async () => {},\n    boot: async () => {\n      if (outcome === \"local\") page.emit(\"pageerror\", new Error(\"Failed to fetch dynamically imported module: http://localhost:6274/@fs/renderer.ts?internal=1\"));\n      if (outcome === \"external\") page.emit(\"pageerror\", new Error(\"Failed to fetch dynamically imported module: https://example.com/@fs/renderer.ts\"));\n      if (outcome !== \"ready\") throw new Error(\"boot failure\");\n      page.emit(\"response\", { url: () => \"http://localhost:6274/semio_hub_stdio_office_component.core.wasm\", status: () => 200, ok: () => true });\n    },\n  };\n}\n\n" + source[a:b] + "outcomes = [\"local\", \"ready\"];\nconst accepted = await bootReplaySession();\nassert.deepEqual([...(accepted.coreUrls)], [\"http://localhost:6274/semio_hub_stdio_office_component.core.wasm\"]);\nassert.equal(sessions, 2);\nassert.equal(closed, 1);\noutcomes = [\"external\", \"ready\"]; sessions = 0; closed = 0;\nawait assert.rejects(bootReplaySession(), /boot failure/);\nassert.equal(sessions, 1);\nassert.equal(closed, 1);\noutcomes = [\"local\", \"local\", \"ready\"]; sessions = 0; closed = 0;\nawait assert.rejects(bootReplaySession(), /boot failure/);\nassert.equal(sessions, 2);\nassert.equal(closed, 2);\nconsole.log(\"Startup retry passed local failure recovery, unrelated-fault refusal, bounded exhaustion and boot-time core capture.\");\n", encoding="utf-8")
    subprocess.run(["repo", "tools", "exec", "--light", "bun", "--", str(path)], check=True)
