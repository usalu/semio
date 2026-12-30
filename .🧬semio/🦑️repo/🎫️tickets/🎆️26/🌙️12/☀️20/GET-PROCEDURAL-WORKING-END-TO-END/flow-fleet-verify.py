"""🚢️ Retries the flow-core verdicts on named fleet workers until each target ran once.

Usage: python3 flow-fleet-verify.py [rounds]
"""
import os, pathlib, subprocess, sys, time

E = "✏️s/🔌️plugins/🌊️flow/🧩️extensions"
N = "🧰️framework/🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine/🧪️tests"
F = "🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🧪️tests"
EXTENSIONS = ["📃️list", "🧮️math", "🧠️logic", "📝️text", "📖️dictionary", "🏗️bim"]
TARGETS = {
    "rust-neural": [f"{N}/🔬️unit/🦀️.rs"],
    **{f"rust-{name}": [f"{E}/{name}/🧪️tests/🔬️unit/🦀️.rs"] for name in EXTENSIONS},
    "rust-flow-host": [f"{F}/🔬️unit/🦀️.rs"],
    "rust-board": ["🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/⚙️engine/🧪️tests/🔬️engine-unit/🦀️.rs"],
    "ts-renderer": ["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🔎️renderer-twins/🟦️.ts"],
    "ts-oracles": [f"{E}/🧮️math/🧪️tests/⏱️retained-math/🟦️.ts", *[f"{E}/{name}/🧪️tests/🧮️operators/🟦️.ts" for name in EXTENSIONS if name != "🧮️math"], f"{N}/🩹️fault-isolation/🟦️.ts", f"{N}/🪢️lacing/🟦️.ts"],
}
WORKERS = ["g1-m05", "g1-m20", "g1-m07", "g1-m11", "g1-m15", "g1-m13", "g1-m18", "g1-m01", "g1-m04", "g1-server"]
TICKET = pathlib.Path(__file__).parent
done = set()
for _ in range(int(sys.argv[1]) if len(sys.argv) > 1 else 12):
    for name, files in TARGETS.items():
        if name in done:
            continue
        log = TICKET / "🗑️generated" / f"flow-fleet-{name}.log"
        for worker in WORKERS:
            with open(log, "w", encoding="utf-8") as out:
                code = subprocess.run(["repo", "fleet", "run", f"--on={worker}", "--seconds=3600", "test-file", "--json", "--", *files], stdout=out, stderr=subprocess.STDOUT, env={**os.environ, "SEMIO_LANGUAGE": "en"}).returncode
            tail = [line for line in log.read_text(encoding="utf-8", errors="replace").splitlines() if line.strip()]
            line = f"{time.strftime('%H:%M')} {name} {worker} exit {code} {(tail[-2] if len(tail) > 1 else '')[:200]}"
            print(line, flush=True)
            with open(TICKET / "flow-fleet-attempts.md", "a", encoding="utf-8") as record:
                record.write(f"- {line}\n")
            if code not in (2, 75):
                done.add(name)
                break
    if len(done) == len(TARGETS):
        break
    time.sleep(180)
