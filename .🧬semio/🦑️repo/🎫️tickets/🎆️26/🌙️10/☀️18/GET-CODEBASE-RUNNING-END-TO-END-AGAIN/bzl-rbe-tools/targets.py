# maps each authored source file (src/...) to its live target path; shared by mkoverlay.py and apply.py
L = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"
B = L + "/🏗️build"
S = B + "/🏃️execution/🐳️service"
NEW = {
    "service.schema.json": B + "/🏃️execution/🧬️schema/🐳️remote-execution-service.json",
    "service.json": S + "/🔣️.json",
    "service.ts": S + "/🟦️.ts",
    "test.ts": S + "/🧪️tests/🟦️.ts",
    "fixture.json": S + "/🧪️tests/🧫️fixtures/🔣️.json",
    "probe.ts": B + "/🏃️execution/🧪️tests/🔬️probes/🟦️.ts",
    "stack/compose.yaml": S + "/🐳️stack/compose.yaml",
    **{f"stack/config/{name}.json": f"{S}/🐳️stack/config/{name}.json" for name in ["frontend", "runner", "scheduler", "storage", "worker-linux-arm64", "worker-linux-x64"]},
}
