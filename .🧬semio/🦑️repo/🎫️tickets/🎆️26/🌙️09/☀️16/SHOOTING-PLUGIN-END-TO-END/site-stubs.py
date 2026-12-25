"""🧩️ Gives crates that manifests of the build copy name but nobody has published an empty manifest, only so that the lock resolves; Shooting never compiles them. Usage: python3 -I <this file> <copy>"""
import os, re, sys

def paths(text):
    for name, body in re.findall(r'^([\w-]+)\s*=\s*\{([^}]*)\}', text, re.M):
        yield from ((name, path) for path in re.findall(r'\bpath\s*=\s*"([^"]+)"', body))
    for name, body in re.findall(r'^\[[^\]\n]*dependencies\.([\w-]+)\]\n((?:[^\[\n][^\n]*\n?)*)', text, re.M):
        yield from ((name, path) for path in re.findall(r'^path\s*=\s*"([^"]+)"', body, re.M))


copy, more = os.path.abspath(sys.argv[1]), True
while more:
    more = False
    for base in ("✏️s", "🌎️hub", "🧰️framework"):
        for folder, folders, files in os.walk(os.path.join(copy, base)):
            folders[:] = [name for name in folders if name not in ("node_modules", "target")]
            if "Cargo.toml" not in files:
                continue
            for name, path in paths(open(os.path.join(folder, "Cargo.toml"), encoding="utf8").read()):
                target = os.path.normpath(os.path.join(folder, path))
                if path.endswith(".rs") or os.path.exists(os.path.join(target, "Cargo.toml")):
                    continue
                if "🎥️shooting" in target or not target.startswith(copy):
                    sys.exit(f"missing for real: {target}")
                os.makedirs(target, exist_ok=True)
                open(os.path.join(target, "Cargo.toml"), "w", encoding="utf8").write(f'[package]\nname = "{name}"\nversion = "0.1.0"\nedition = "2021"\n\n[lib]\npath = "stub.rs"\n')
                open(os.path.join(target, "stub.rs"), "w").close()
                print("stub", name, os.path.relpath(target, copy))
                more = True
