import os, re, sys
root = sys.argv[1]
for d, dn, fs in os.walk(root):
    dn[:] = [x for x in dn if x not in (".git", "node_modules", ".cache", "target", "🗑️generated")]
    if "Cargo.toml" not in fs:
        continue
    p = os.path.join(d, "Cargo.toml")
    sec = ""
    name = ""
    for line in open(p, encoding="utf-8", errors="replace"):
        s = line.strip()
        if s.startswith("["):
            sec = s
            continue
        if sec == "[package]" and s.startswith("name"):
            name = s.split("=", 1)[1].strip().strip('"')
        prod = re.search(r"(^\[(target\..*\.)?(build-)?dependencies(\.|\])|^\[(target\..*\.)?(build-)?dependencies\.)", sec) and "dev-" not in sec
        if prod and ("-tests" in s.split("=")[0] or "-tests" in s or "🧪️tests" in s or "-tests" in sec):
            print(f"{os.path.relpath(p, root)}\t{name}\t{sec}\t{s[:160]}")
