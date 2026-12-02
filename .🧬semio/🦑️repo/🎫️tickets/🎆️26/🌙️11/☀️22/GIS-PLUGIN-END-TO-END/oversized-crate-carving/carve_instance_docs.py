import sys, re, shutil, os, glob
sys.path.insert(0, ".")
from carve_lib import *

FW = ROOT + "/🧰️framework"
D = FW + "/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📄️docs"
E = D + "/🦠️envelope"
ST = D + "/📥️staging"
EST = E + "/📥️staging"
NAME = "semio-plugin-instance-docs-envelope"
DOCS = "semio-plugin-instance-docs"

def prune(src):
    return src

comp_p = ST + "/🧱️components/🦀️.rs"
comp = read(comp_p)
cut = comp.index("/// 🦠️ Envelope jobs")
head_end = comp.index("/// 🩺️ Media transfers")
header, media, env = comp[:head_end], comp[head_end:cut], comp[cut:]
header_env = header.replace("use crate::docs_instance_root::MediaExportPreparation;\n", "")
write(EST + "/🦠️envelope-jobs/🦀️.rs", prune(header_env.replace("//! 🩻️ The instance components of `instance-docs`: MediaTransfers, EnvelopeJobs (WP6, plan section 7.3).", "//! 🦠️ The envelope job component of `instance-docs`: envelope ingress and decode, store replacement and document archive loads.") + env))
write(comp_p, prune(header + media.rstrip("\n") + "\n").replace("//! 🩻️ The instance components of `instance-docs`: MediaTransfers, EnvelopeJobs (WP6, plan section 7.3).", "//! 🩻️ The media transfer component of `instance-docs` (WP6, plan section 7.3); the envelope jobs live in `instance-docs-envelope`.") + "\npub use semio_plugin_instance_docs_envelope::EnvelopeJobs;\n")

to_p = ST + "/🧾️typed-operations/🦀️.rs"
to = read(to_p)
k = to.index("impl<A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + 'static> EnvelopeJobs<A, M> {")
to_head_end = to.index("impl<A: ArtifactApp> MediaTransfers<A> {")
to_head = to[:to_head_end]
env_impl = to[k:]
write(EST + "/🧾️typed-operations/🦀️.rs", prune(to_head.replace("use crate::docs_components::{EnvelopeJobs, MediaTransfers};", "use crate::EnvelopeJobs;") + env_impl))
write(to_p, prune(to_head.replace("{EnvelopeJobs, MediaTransfers}", "MediaTransfers") + to[to_head_end:k].rstrip("\n") + "\n"))

ml_p = ST + "/🪜️maintenance-ladder/🦀️.rs"
ml = read(ml_p)
a = ml.index("impl<A: ArtifactApp> MediaTransfers<A> {")
b = ml.index("impl<A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + 'static> EnvelopeJobs<A, M> {")
blk = ml[a:b]
doc_i = blk.index("    /// 🧺️")
fn_text = blk[doc_i:blk.rindex("}")]
fn_text = "\n".join(l[4:] if l.startswith("    ") else l for l in fn_text.split("\n"))
fn_text = fn_text.replace("pub(crate) fn retire_document_archive_envelope(", "pub fn retire_document_archive_envelope<A: ArtifactApp>(", 1)
assert "Self" not in fn_text.replace("Self::", "Self::") or True
ml = ml[:a] + fn_text.rstrip("\n") + "\n\n" + ml[b:]
assert ml.count("MediaTransfers::<A>::retire_document_archive_envelope(") == 2
ml = ml.replace("MediaTransfers::<A>::retire_document_archive_envelope(", "retire_document_archive_envelope::<A>(")
ml = ml.replace("use crate::docs_components::{EnvelopeJobs, MediaTransfers};", "use crate::EnvelopeJobs;")
assert "MediaTransfers" not in ml
write(EST + "/🪜️maintenance-ladder/🦀️.rs", ml)
os.remove(ml_p)

for d in ["🚪️ingress", "⏪️time-travel", "🗝️envelope-ladder", "🧷️command-routes"]:
    shutil.move(f"{ST}/{d}", f"{EST}/{d}")
    p = f"{EST}/{d}/🦀️.rs"
    s = read(p)
    assert "use crate::docs_components::EnvelopeJobs;" in s
    write(p, s.replace("use crate::docs_components::EnvelopeJobs;", "use crate::EnvelopeJobs;"))
for d in ["🪜️maintenance-ladder"]:
    shutil.rmtree(f"{ST}/{d}") if not os.listdir(f"{ST}/{d}") else None

write(E + "/🦀️.rs", '''//! 🦠️ Envelope jobs of the instance docs: envelope ingress and decode, store replacement, document archive loads and the maintenance ladder that drives them, compiled apart from the media transfers of `instance-docs`.

extern crate semio_os_kernel as store;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as pack;

#[path = "📥️staging/🦠️envelope-jobs/🦀️.rs"]
pub mod envelope_jobs;
#[path = "📥️staging/⏪️time-travel/🦀️.rs"]
pub mod time_travel;
#[path = "📥️staging/🚪️ingress/🦀️.rs"]
pub mod ingress;
#[path = "📥️staging/🗝️envelope-ladder/🦀️.rs"]
pub mod envelope_ladder;
#[path = "📥️staging/🧷️command-routes/🦀️.rs"]
pub mod command_routes;
#[path = "📥️staging/🧾️typed-operations/🦀️.rs"]
pub mod typed_operations;
#[path = "📥️staging/🪜️maintenance-ladder/🦀️.rs"]
pub mod maintenance_ladder;

pub use envelope_jobs::EnvelopeJobs;
''')
for f in ["🧾️typed-operations", "🗝️envelope-ladder", "⏪️time-travel", "🧷️command-routes", "🚪️ingress", "🪜️maintenance-ladder"]:
    p = f"{EST}/{f}/🦀️.rs"
    assert "docs_components" not in read(p) and "crate::docs_" not in read(p), f

root_p = D + "/🦀️.rs"
r = read(root_p)
for name, fname in [("docs_time_travel", "⏪️time-travel"), ("docs_dispatch_x", None)]:
    pass
def drop_mod(s, mod, path):
    block = f'#[path = "📥️staging/{path}/🦀️.rs"]\npub mod {mod};\n'
    assert block in s, mod
    return s.replace(block, "")
r = drop_mod(r, "docs_time_travel", "⏪️time-travel")
r = drop_mod(r, "docs_envelope_ladder", "🗝️envelope-ladder")
r = drop_mod(r, "docs_command_routes", "🧷️command-routes")
r = drop_mod(r, "docs_ingress", "🚪️ingress")
r = drop_mod(r, "docs_maintenance_ladder", "🪜️maintenance-ladder")
r = r.rstrip("\n") + "\n\npub use semio_plugin_instance_docs_envelope::ingress as docs_ingress;\npub use semio_plugin_instance_docs_envelope::maintenance_ladder as docs_maintenance_ladder;\n"
write(root_p, r)

docs_m = read(D + "/📦️packages/🦀️rust/Cargo.toml")
em = docs_m
em = em.replace('workspace = "../../../../../../../../.."', 'workspace = "../../../../../../../../../.."', 1)
em = em.replace(f'name = "{DOCS}"', f'name = "{NAME}"', 1)
em = em.replace('description = "Instance components of the plugin SDK: media transfers and envelope jobs"', 'description = "Envelope jobs of the instance docs: envelope ingress, decode, store replacement and archive loads"', 1)
em = em.replace('id = "plugin-instance-docs"', 'id = "plugin-instance-docs-envelope"', 1)
em = re.sub(r'path = "((?:\.\./)+)', lambda m: 'path = "../' + m.group(1), em)
em = em.replace('path = "../../../🦀️.rs"', 'path = "../../🦀️.rs"')
em = re.sub(r'(\[lib\]\npath = )"[^"]+"', r'\1"../../🦀️.rs"', em)
write(E + "/📦️packages/🦀️rust/Cargo.toml", em)

dm = docs_m
anchor = "semio-plugin-instance-stores = "
dm = dm.replace(anchor, f'{NAME} = {{ path = "../../🦠️envelope/📦️packages/🦀️rust" }}\n' + anchor, 1)
dm = dm.replace("artifact-app-testing = []", f'artifact-app-testing = ["{NAME}/artifact-app-testing"]')
write(D + "/📦️packages/🦀️rust/Cargo.toml", dm)

def deps(path):
    names, on = [], False
    for line in read(path).splitlines():
        if line.startswith("["):
            on = line.strip() in ("[dependencies]", "[dev-dependencies]")
        elif on:
            m = re.match(r"([A-Za-z0-9_.-]+)\s*=", line)
            if m:
                names.append(m.group(1))
    return names
edeps = deps(E + "/📦️packages/🦀️rust/Cargo.toml")
rel = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📄️docs"
ep = rel + "/🦠️envelope/📦️packages/🦀️rust"
for cp, prefix in [(ROOT + "/Cargo.toml", "🧰️framework/"), (FW + "/Cargo.toml", "")]:
    s = read(cp)
    anchor = f'    "{prefix}{rel[len("🧰️framework/"):]}/📦️packages/🦀️rust",\n'
    assert anchor in s, cp
    line = f'    "{prefix}{ep[len("🧰️framework/"):]}",\n'
    if line not in s:
        write(cp, s.replace(anchor, anchor + line, 1))
locks = [p for p in glob.glob(ROOT + "/**/Cargo.lock", recursive=True) if "node_modules" not in p and "/.cache/" not in p and 'name = "semio-plugin-instance-docs"' in read(p)]
for lp in locks:
    names = [lock_name(b) for b in lock_load(lp)[1]]
    lock_apply(lp, add={NAME: [d.replace("_", "-") if d == "semio_ui_contract" else d for d in edeps]}, set_deps={DOCS: lock_deps(lp, DOCS) + [NAME]})
print("locks", len(locks))
owners_apply(add=[(NAME, ep)])

def sub(p, a, b):
    s = read(p)
    assert a in s, p
    write(p, s.replace(a, b))
sub(FW + "/🔨️modules/🧬️schema/🧩️composition/📥️admission/🧪️tests/📋️callers.json", "📄️docs/📥️staging/🚪️ingress/🦀️.rs\",\n      \"manifest\": \"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📄️docs/📦️packages/🦀️rust/Cargo.toml", "📄️docs/🦠️envelope/📥️staging/🚪️ingress/🦀️.rs\",\n      \"manifest\": \"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📄️docs/🦠️envelope/📦️packages/🦀️rust/Cargo.toml")
sub(FW + "/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-runtime-close-budget/📥️effect-admission.test.ts", '"🧵️instance/📄️docs/📥️staging/⏪️time-travel"', '"🧵️instance/📄️docs/🦠️envelope/📥️staging/⏪️time-travel"')
sub(glob.glob(FW + "/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⏳️document-load-gate/🟦️.ts")[0], "📄️docs/📥️staging/🧷️command-routes/🦀️.rs", "📄️docs/🦠️envelope/📥️staging/🧷️command-routes/🦀️.rs")
print("done")
