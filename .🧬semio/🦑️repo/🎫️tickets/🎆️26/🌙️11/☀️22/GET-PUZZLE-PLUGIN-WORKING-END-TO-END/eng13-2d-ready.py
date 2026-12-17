import hashlib, os, re, sys
sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from eng13_pkgkit import manifest
root = "/home/deck/semio"
A = root + "/✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d"
S = A + "/🏅️standards/🔖️1/🪆️subsets/✳️any"
C = S + "/🧬️schema/📸️snapshot/🧪️tests/🧬️retained-clone"
PK = C + "/📦️packages/🦀️rust"
out = os.path.dirname(os.path.abspath(__file__)) + "/ready/engine-crates/2d"
LIB = "semio_s_artifact_puzzle_2d_mutations"
def md5(p): return hashlib.md5(open(p, "rb").read()).hexdigest()
def put(name, body, live):
    open(out + "/" + name, "w").write(body)
    if live: open(out + "/" + name + ".base.md5", "w").write(md5(live) + "  " + live.replace(root + "/", "") + "\n")
rc = C + "/🦀️.rs"
rc_new = open(rc).read().replace("crate::", LIB + "::")
put("retained-clone.🦀️.rs.new", rc_new, rc)
wf = S + "/🚪️io/💾️binary/🧬️mutations/🧪️tests/🔬️wire-format-guard/🦀️.rs"
wf_new = "extern crate semio_os_kernel as protocol;\n" + open(wf).read().replace("crate::", LIB + "::")
put("wire-format-guard.🦀️.rs.new", wf_new, wf)
mir = PK + "/🪞️mirror/🦀️.rs"
t = open(mir).read()
blk = '                        #[cfg(test)]\n                        #[path = "../../../🦀️.rs"]\n                        pub mod retained_clone_tests;\n'
assert t.count(blk) == 1
put("mirror.🦀️.rs.new", t.replace(blk, ""), mir)
io = S + "/🚪️io/💾️binary/🧬️mutations/🦀️.rs"
t = open(io).read()
blk = '//#region 🔒️WireFormatGuard\n#[cfg(test)]\n#[path = "🧪️tests/🔬️wire-format-guard/🦀️.rs"]\nmod wire_format_guard;\n//#endregion 🔒️WireFormatGuard\n'
assert t.count(blk) == 1
put("io-binary.🦀️.rs.new", t.replace(blk, ""), io)
ut = S + "/🧬️schema/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs"
ut_new = "extern crate semio_os_kernel as protocol;\n" + open(ut).read().replace("crate::", LIB + "::")
put("unit.🦀️.rs.new", ut_new, ut)
er = S + "/🧬️schema/🧬️mutations/🦀️.rs"
et = open(er).read()
eblk = '//#region 🧪️Tests\n#[cfg(test)]\n#[path = "🧪️tests/🔬️unit/🦀️.rs"]\nmod tests;\n//#endregion 🧪️Tests\n'
assert et.count(eblk) == 1
put("enum.🦀️.rs.new", et.replace(eblk, ""), er)
cm = PK + "/Cargo.toml"
t = open(cm).read().rstrip("\n")
rel_rc = os.path.relpath(rc, PK); rel_wf = os.path.relpath(wf, PK); rel_ut = os.path.relpath(ut, PK)
t += f'\n\n[[test]]\nname = "retained-clone"\nrequired-features = ["testkit"]\npath = "{rel_rc}"\n\n[[test]]\nname = "wire-format-guard"\nrequired-features = ["testkit"]\npath = "{rel_wf}"\n\n[[test]]\nname = "unit"\nrequired-features = ["testkit"]\npath = "{rel_ut}"\n'
put("Cargo.toml.new", t, cm)
if len(sys.argv) > 1:
    g = sys.argv[1]
    d = g + "/eng13-2d-pkg"
    os.makedirs(d, exist_ok=True)
    m = manifest(A, PK, "eng13-2d-mutations", LIB, "lib.rs", [("retained-clone", ["testkit"], out + "/retained-clone.🦀️.rs.new"), ("wire-format-guard", ["testkit"], out + "/wire-format-guard.🦀️.rs.new")])
    open(d + "/Cargo.toml", "w").write(m)
    open(d + "/lib.rs", "w").write(f'extern crate semio_os_kernel as protocol;\nextern crate semio_os_kernel as dsl;\nextern crate semio_os_kernel as store;\nextern crate semio_os_kernel as vcs;\nextern crate semio_framework_value_derive as value_derive;\nextern crate self as {LIB};\n#[path = "{PK}/🦀️.rs"]\nmod real;\npub use real::*;\n')
print(rel_rc, rel_wf)
