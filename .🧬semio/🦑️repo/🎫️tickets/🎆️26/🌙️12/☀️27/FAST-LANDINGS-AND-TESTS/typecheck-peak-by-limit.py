"""📏️ Peak of TypeScript 7 over the selection of a stage check (changed scripts and their importers, in parts of 96) at several GOMEMLIMIT values, one process at a time. Run from the repository root under `bounded.py`. Usage: python3 -I typecheck-peak-by-limit.py <stage> <GOMEMLIMIT MiB>..."""
import json, os, re, subprocess, sys, tempfile
R = os.getcwd() + "/"; S = os.path.expanduser("~/.local/share/semio/")
L = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/"
stage, limits = sys.argv[1], sys.argv[2:]
T = S + stage + "/tree/"
changed = sorted(p for a, _, fs in os.walk(T) for f in fs for p in [os.path.relpath(os.path.join(a, f), T)] if f.endswith(".ts") and not f.endswith(".d.ts") and os.path.isfile(R + p))
plan = subprocess.run(["repo", "typecheck", "--dry-run", "--language=en", "--", *changed], capture_output=True, text=True, check=True, env={**os.environ, "SEMIO_REPO_SELF_REINSTALL": "off"}).stdout
files = [m.group(1) for m in re.finditer(r"^(?:importer|touched)  (.+\.(?:ts|tsx|mts))$", plan, re.M) if not m.group(1).endswith(".d.ts")]
parts = [files[i:i + 96] for i in range(0, len(files), 96)]
print(f"{stage}: {len(changed)} changed, {len(files)} selected, {len(parts)} parts", flush=True)
with tempfile.TemporaryDirectory() as out:
    for limit in limits:
        for index, part in enumerate(parts):
            config = f"{out}/part-{index}.json"
            json.dump({"extends": R + L + "📦️packages/🟦️typescript/tsconfig.json", "compilerOptions": {"noEmit": True, "incremental": False, "typeRoots": [R + "node_modules/@types"], "pretty": False, "noUncheckedSideEffectImports": False}, "include": [], "files": [R + p for p in part]}, open(config, "w"), ensure_ascii=False)
            run = subprocess.run(["/usr/bin/time", "-l", R + "node_modules/@typescript/typescript-darwin-arm64/lib/tsc", "-p", config, "--checkers", "1", "--extendedDiagnostics"], capture_output=True, text=True, env={**os.environ, "GOMEMLIMIT": limit + "MiB"})
            text = run.stdout + run.stderr
            pick = lambda pattern: (re.search(pattern, text) or [None, None])[1]
            peak = pick(r"(\d+)\s+peak memory footprint")
            loaded, seconds = pick(r"Files:\s+(\d+)"), pick(r"Total time:\s+([\d.]+)s")
            print(f"GOMEMLIMIT {limit} part {index}: exit {run.returncode} loaded {loaded} peak MB {int(peak) >> 20 if peak else '-'} seconds {seconds}", flush=True)
