import re, subprocess, sys, os
sys.path.insert(0, os.path.dirname(__file__))
import stage as S
ST = sys.argv[1]
root = S.ROOT
files = subprocess.run(["git", "grep", "-l", "install_default_schema_leaf_reader(", "--", "*.rs"], cwd=root, capture_output=True, text=True).stdout.split("\n")
files = [f for f in files if f and "🎫" not in f and "schema/📇️registry/" not in f]
pat = re.compile(r'(    #\[cfg\(target_arch = "wasm32"\)\]\n)(    semio_framework_schema_registry::install_default_schema_leaf_reader\()([\w:]+), ""\);\n    #\[cfg\(not\(target_arch = "wasm32"\)\)\]\n    semio_framework_schema_registry::install_default_schema_leaf_reader\(\3, env!\("CARGO_MANIFEST_DIR"\)\);\n')
changed = 0
for rel in files:
    S.add(ST, rel)
    p = os.path.join(ST, "tree", rel)
    s = open(p).read()
    n, k = pat.subn(lambda m: m.group(2) + m.group(3) + ");\n", s)
    if k == 0 or "CARGO_MANIFEST_DIR" in n:
        print("NOMATCH", rel, k)
    open(p, "w").write(n)
    changed += k
print(len(files), changed)
