#!/usr/bin/env python3
"""📏️ Peak memory and time of the native compiler over a configuration as stage A writes it, one run after the other, each under its own grant (bounded.py ends a run that passes it, so no figure is guessed). Cases: <label>:<GOMEMLIMIT MiB>:<flags, comma separated>:<roots selector>. Selectors: small, gates, two (fleet-collect and its pressure-repeat test), n<count> (that many library sources, seed 1). Usage: typecheck-7-measure.py <booking MB> <case>... (run from the repository root)."""
import glob, json, os, random, re, subprocess, sys
R = os.getcwd() + "/"; T = os.path.dirname(os.path.abspath(__file__)); G = T + "/🗑️generated/measure"; os.makedirs(G, exist_ok=True)
L = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/"; B = L + "🏗️build/"
tsc = R + "node_modules/@typescript/typescript-darwin-arm64/lib/tsc"
listed = subprocess.run(["git", "ls-files", "-z", "--", L], capture_output=True).stdout.decode().split("\0")
sources = sorted(p for p in listed if p.endswith(".ts") and not p.endswith(".d.ts") and "🧪️tests" not in p and ".test." not in p and os.path.isfile(p))
def roots(selector):
    if selector == "small": return [B + "⚙️operations/🗜️runtime/🟦️.ts"]
    if selector == "gates": return [B + "🚉️land/🔬️gates/🟦️.ts"]
    named = {"warden": "🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🟦️.ts", "capacity": "🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🟦️.ts", "work": L + "⚡️caching/💾️storage/🧾️ledger/🟦️.ts", "collect": B + "🧺️fleet-collect/🟦️.ts", "real": B + "🧺️fleet-collect/🔌️real/🟦️.ts", "sweep": B + "🧹️cache-gc/🪣️stage-sweep/🟦️.ts"}
    if selector in named: return [named[selector]]
    if selector == "two": return [B + "🧺️fleet-collect/🟦️.ts"] + sorted(p for p in glob.glob(B + "🧺️fleet-collect/🧪️tests/*pressure*repeat*") if p.endswith(".ts"))[:1]
    return random.Random(1).sample(sources, int(selector[1:]))
for case in sys.argv[2:]:
    label, limit, flags, selector = case.split(":"); files = roots(selector); config = f"{G}/{label}.json"
    json.dump({"extends": R + L + "📦️packages/🟦️typescript/tsconfig.json", "compilerOptions": {"noEmit": True, "incremental": False, "typeRoots": [R + "node_modules/@types"], "pretty": False, "noUncheckedSideEffectImports": False}, "include": [], "files": [R + p for p in files]}, open(config, "w"), ensure_ascii=False)
    command = ["python3", "-I", T + "/../FAST-LANDINGS-AND-TESTS/bounded.py", f"--memory={sys.argv[1]}", "--minutes=10", "--", "/usr/bin/time", "-l", "/usr/bin/env", f"GOMEMLIMIT={limit}MiB", tsc, "-p", config, "--checkers", "1", "--extendedDiagnostics", *[f for f in flags.split(",") if f]]
    run = subprocess.run(command, capture_output=True, text=True); text = run.stdout + run.stderr; open(f"{G}/{label}.log", "w").write(text)
    pick = lambda pattern: (re.search(pattern, text) or [None, "-"])[1]
    peak = pick(r"(\d+)\s+peak memory footprint"); peak = int(peak) >> 20 if peak != "-" else "-"
    loaded, seconds, ended = pick(r"Files:\s+(\d+)"), pick(r"Total time:\s+([\d.]+)s"), pick(r"\[bounded\] ENDED: (\d+ MB)")
    print(f"{label}: roots {len(files)} GOMEMLIMIT {limit} flags {flags or '-'} exit {run.returncode} loaded {loaded} peak MB {peak} seconds {seconds} errors {text.count('error TS')}" + (f" ENDED over the grant at {ended}" if ended != "-" else ""), flush=True)
