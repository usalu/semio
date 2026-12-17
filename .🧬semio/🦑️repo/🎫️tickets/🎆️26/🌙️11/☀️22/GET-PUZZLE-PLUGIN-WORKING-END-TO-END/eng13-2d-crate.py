import os, re, shutil, sys
sys.dont_write_bytecode = True
T = os.path.dirname(os.path.abspath(__file__)); G = T + "/🗑️generated"
E = G + "/eng13-2d-eng"; P = G + "/eng13-2d-pkg2"; S = G + "/m2d13s7-pkg"; F = T + "/ready/m2d13-final"; K = T + "/ready/engine-crates/2d"
if os.path.exists(E): shutil.rmtree(E)
os.makedirs(E); os.makedirs(P, exist_ok=True)
for d in ("🦀️.rs", "📐️rows", "➕️inserts", "➖️removes", "🪺️nested", "🌊️cascades", "✋️selection"):
    (shutil.copytree if os.path.isdir(F + "/" + d) else shutil.copy)(F + "/" + d, E + "/" + d)
r = open(E + "/🦀️.rs").read()
nine = 'RetainedDiagnosticPart::Detail(3),RetainedDiagnosticPart::Text(" their connection was recorded under")]'
assert r.count(nine) == 1
open(E + "/🦀️.rs", "w").write(r.replace(nine, "RetainedDiagnosticPart::Detail(3)]"))
open(E + "/8-PART-VARIANT.txt", "w").write("Check copy only: DRIFT_FAR_PARTS has 8 parts (no trailing connection-recorded text) because RETAINED_DIAGNOSTIC_PARTS is 8 until step 4 lands; the product file ready/m2d13-final/🦀️.rs has 9.\n")
m = open(S + "/mirror.rs").read()
L = m.split("\n"); out = []; k = 0
while k < len(L):
    s = L[k].strip()
    if s == "#[cfg(test)]" and "retained-clone" in L[k + 1] and "retained_clone_tests" in L[k + 2]: k += 3; continue
    if s == '#[cfg(any(test, feature = "testkit"))]' and (k + 1 < len(L)) and ("m2d13s7-pkg/engine.rs" in L[k + 1] or "pub use retained::" in L[k + 1]): k += 1; continue
    if "m2d13s7-pkg/engine.rs" in L[k]: L[k] = re.sub(r'path = "[^"]*"', 'path = "' + E + '/🦀️.rs"', L[k])
    out.append(L[k]); k += 1
m = "\n".join(out)
open(P + "/mirror.rs", "w").write(m)
shutil.copy(S + "/lib.rs", P + "/lib.rs")
c = open(S + "/Cargo.toml").read().replace("m2d13s7-mutations", "eng13-2d-pkg2")
c = re.sub(r'path = "[^"]*m2d13s7-tests/🦀️.rs"', 'path = "' + F + '/🧪️tests/🦀️.rs"', c)
for n, p in (("retained-clone", K + "/retained-clone.🦀️.rs.new"), ("wire-format-guard", K + "/wire-format-guard.🦀️.rs.new"), ("unit", K + "/unit.🦀️.rs.new")):
    c += f'\n[[test]]\nname = "{n}"\nrequired-features = ["testkit"]\npath = "{p}"\n'
open(P + "/Cargo.toml", "w").write(c)
if not os.path.exists(P + "/Cargo.lock"): shutil.copy(S + "/Cargo.lock", P + "/Cargo.lock")
