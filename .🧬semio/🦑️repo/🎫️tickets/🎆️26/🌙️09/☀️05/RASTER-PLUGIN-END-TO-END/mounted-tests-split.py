"""✂️ Writes the patch that splits the raster mounted test crate of a copy into a fixtures library and one test crate per topic.

Usage: mounted-tests-split.py <copy> <patch>. The copy is only read; the patch is made from two scratch trees.
"""
import json, os, re, shutil, subprocess, sys, tempfile

copy, patch = sys.argv[1], os.path.abspath(sys.argv[2])
ticket = os.path.dirname(os.path.abspath(__file__))
editor = "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor"
tests, unit = f"{editor}/🧪️tests", f"{editor}/🧪️tests/🔬️unit"
workspace = "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/Cargo.toml"
laws = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️testing/🧪️artifact-app-laws/🦀️.rs"
sweep = f"{unit}/🪫️load-grant-sweep/🦀️.rs"
work = tempfile.mkdtemp(prefix="split-")
before, after = f"{work}/a", f"{work}/b"


def read(path, root=None):
    return open(os.path.join(root or copy, path), encoding="utf-8").read()


def put(tree, path, text):
    os.makedirs(os.path.dirname(f"{tree}/{path}"), exist_ok=True)
    open(f"{tree}/{path}", "w", encoding="utf-8").write(text)


def change(path, edit):
    put(before, path, read(path))
    put(after, path, edit(read(path)))


def once(text, old, new):
    assert text.count(old) == 1, (old, text.count(old))
    return text.replace(old, new)


def taken(name, path):
    """📥️ The content one of the ticket's patches gives a file of the probe or reopen crate, built on an empty scratch tree."""
    scratch = f"{work}/{name}"
    os.makedirs(scratch, exist_ok=True)
    parts = re.split(r"(?m)^(?=diff --git )", read(f"{name}.patch", ticket))
    subprocess.run(["patch", "-s", "-f", "-p1", "-F0", "-d", scratch], input="".join(part for part in parts if "\n--- /dev/null\n" in part), text=True, check=True)
    return read(path, scratch)


def probe():
    """🔎️ The photo probe in its final form: colour's test patch, then sizes, bare identity and stages on top."""
    scratch = f"{work}/probe"
    path = f"{unit}/🪫️photo-import-probe/🦀️.rs"
    parts = re.split(r"(?m)^(?=--- (?:a/|/dev/null))", read("photo-import-probe-test.patch", ticket))
    [added] = [part for part in parts if part.startswith("--- /dev/null") and "photo-import-probe/🦀️.rs" in part.split("\n", 2)[1]]
    os.makedirs(scratch, exist_ok=True)
    subprocess.run(["patch", "-s", "-p1", "-F0", "-d", scratch], input=added.split("\ndiff ")[0].rstrip("\n") + "\n", text=True, check=True)
    for name in ["photo-import-probe-sizes", "photo-import-probe-bare-identity", "photo-import-probe-stages"]:
        subprocess.run(["patch", "-s", "-p1", "-F0", "-d", scratch, "-i", f"{ticket}/{name}.patch"], check=True)
    return read(path, scratch)


mounted_manifest = read(f"{tests}/🥣️mounted/📦️packages/🦀️rust/Cargo.toml")
dev = mounted_manifest.split("[dev-dependencies]\n", 1)[1].strip("\n").split("\n")
shared = [line for line in dev if not line.startswith("image ")]
prefix = "semio-s-artifact-raster-raster-editor"
fixtures = f"{prefix}-mounted-fixtures"
fixtures_use = "use semio_s_artifact_raster_raster_editor_mounted_fixtures::context;"
header = "#![cfg(test)]\nextern crate semio_os_kernel as protocol;\nextern crate semio_os_kernel as store;\n"


def manifest(name, description, dependencies, dev_dependencies, extra=""):
    head = f'[package]\nworkspace = "../../../../../../../../.."\nname = "{name}"\nversion.workspace = true\nedition.workspace = true\nrust-version.workspace = true\ndescription = "{description}"\n\n[package.metadata.semio]\nrole = "library"\n\n[lints]\nworkspace = true\n\n[lib]\npath = "../../🦀️.rs"\n\n'
    return head + extra + "[dependencies]\n" + "".join(f"{line}\n" for line in dependencies) + ("\n[dev-dependencies]\n" + "".join(f"{line}\n" for line in dev_dependencies) if dev_dependencies else "")


def crate(folder, name, description, root, dependencies, dev_dependencies):
    put(after, f"{tests}/{folder}/🦀️.rs", root)
    put(after, f"{tests}/{folder}/📦️packages/🦀️rust/Cargo.toml", manifest(name, description, dependencies, dev_dependencies))


with_fixtures = shared + [f'{fixtures} = {{ path = "../../../🥣️mounted-fixtures/📦️packages/🦀️rust" }}']


def law_crate(folder, name, title, includes, imports=(), extra=()):
    root = f"//! 🧪️ {title}\n{header}{fixtures_use}\n" + "".join(f"{line}\n" for line in imports) + 'include!("../🔬️unit/🧰️prelude/🦀️.rs");\n' + "".join(f'include!("../🔬️unit/{each}/🦀️.rs");\n' for each in includes)
    crate(folder, name, title.rstrip("."), root, [], with_fixtures + [line for line in extra if line not in with_fixtures])


def present(*names):
    return [each for each in names if os.path.exists(os.path.join(copy, unit, each, "🦀️.rs"))]


crate("🥣️mounted-fixtures", fixtures, "The mounted app fixture the raster law crates share, compiled once",
      "//! 🧰️ The mounted app fixture the raster law crates share: what they instantiate through it is compiled here, once.\nextern crate semio_os_kernel as protocol;\nextern crate semio_os_kernel as store;\n#[path = \"../🔬️unit/🧰️context/🦀️.rs\"]\npub mod context;\n", shared, [])

law_crate("🥣️load", f"{prefix}-load-tests", "Raster load laws under starved and host grants.", ["🪫️load-grant-sweep"])
law_crate("🥣️documents", f"{prefix}-documents-tests", "Raster archive, reference and collaboration laws.", present("📥️archive-selection", "🤝️two-client-collaboration", "🧮️import-turns", "🔁️import-rebase", "🗂️stored-references", "📏️folder-import"), extra=["semio-s-artifact-raster-raster-io-formats = { workspace = true }"] if present("🔁️import-rebase") else [])
law_crate("🥣️photo", f"{prefix}-photo-tests", "Raster photo import probe.", ["🪫️photo-import-probe"])
put(after, f"{unit}/🪫️photo-import-probe/🦀️.rs", probe())

reopen_test = f"{unit}/🔁️paged-reopen/🦀️.rs"
reopen_fixture = f"{unit}/🔁️paged-reopen/🧫️fixtures/🔣️.json"
reopen_manifest = f"{tests}/🥣️reopen/📦️packages/🦀️rust/Cargo.toml"
put(after, reopen_test, taken("paged-reopen-crate-on-l2", reopen_test))
put(after, reopen_fixture, read(reopen_fixture, f"{work}/paged-reopen-crate-on-l2"))
reopen_dev = read(reopen_manifest, f"{work}/paged-reopen-crate-on-l2").split("[dev-dependencies]\n", 1)[1].strip("\n").split("\n")
crate("🥣️reopen", f"{prefix}-reopen-tests", "The reopen law of documents above the paged threshold",
      f"//! 🧪️ The reopen law of a raster document above the paged threshold.\n{header}{fixtures_use}\n#[path = \"../🔬️unit/🔁️paged-reopen/🦀️.rs\"]\nmod paged_reopen;\n",
      [], reopen_dev + [with_fixtures[-1]])

kept = present("🏔️mounted-boot-laws", "🧩️changed-tiles", "🫙️stored-on-open")
change(f"{tests}/🥣️mounted/🦀️.rs", lambda _: f"//! 🧪️ Raster editor mounted laws.\n{header}#[path = \"🧪️.rs\"]\nmod unit_tests;\n")
change(f"{tests}/🥣️mounted/🧪️.rs", lambda _: f"{fixtures_use}\n" + 'include!("../🔬️unit/🧰️prelude/🦀️.rs");\n' + "".join(f'include!("../🔬️unit/{each}/🦀️.rs");\n' for each in kept))
change(f"{tests}/🥣️mounted/📦️packages/🦀️rust/Cargo.toml", lambda text: text.rstrip("\n") + "\n" + with_fixtures[-1] + "\n")

if "bare_identity, fixture_identity" not in read(laws):
    change(laws, lambda text: once(text, "    fixture_identity, CallerIdentityWork,", "    bare_identity, fixture_identity, CallerIdentityWork,"))


def folder_identity(text):
    """🪪️ A folder is opened with the id its archive was saved under: save first, and name that id when the identity is bound."""
    if "DEMO_DOCUMENT_ID" in text:
        return text
    reopened = re.search(r"(?s)async fn demo_document_reopens_through_the_paged_receiver\(\) \{.*?\n\}\n", text).group(0)
    load = re.search(r"\n            artifact_app_laws::load_paged_document\(&mut app, &files,(.*)\n", reopened)
    saved = ('\n            artifact_app_laws::load_document(&mut app, &files, &mut artifact_app_laws::fixture_identity(), scope.cx()).await.expect("open the Demo");'
             '\n            let saved = semio_plugin::PluginApp::document_pack(&app).await.expect("the document as its folder stores it");'
             f"\n            artifact_app_laws::load_paged_document(&mut app, &saved,{load.group(1)}\n")
    text = once(text, reopened, reopened.replace(load.group(0), saved))
    marker = "/// 📜️ The version-1 memberless folder archive"
    text = once(text, marker, f'/// 🪪️ The id the Demo\'s archive is written under; a folder is opened with the id its archive was saved under.\nconst DEMO_DOCUMENT_ID: &str = "semio-demo";\n\n{marker}')
    text = once(text, 'let document = PluginApp::document_identity(&app).expect("the document identity");', "let document = DEMO_DOCUMENT_ID;")
    return once(text, "FolderDocumentIdentity::from_label(&document, witness)", "FolderDocumentIdentity::from_label(document, witness)")


if folder_identity(read(sweep)) != read(sweep):
    change(sweep, folder_identity)

folders = ["🥣️mounted-fixtures", "🥣️load", "🥣️documents", "🥣️photo", "🥣️reopen"]
names = [fixtures, f"{prefix}-load-tests", f"{prefix}-documents-tests", f"{prefix}-photo-tests", f"{prefix}-reopen-tests"]
member = '    "🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🥣️mounted/📦️packages/🦀️rust",\n'
profiles = "".join(f'\n[profile.dev.package.{name}]\ndebug = "line-tables-only"\ncodegen-units = 64\n' for name in names + [f"{prefix}-mounted-tests"])
change(workspace, lambda text: once(text, member, member + "".join(member.replace("🥣️mounted", folder) for folder in folders)).rstrip("\n") + "\n" + profiles)


def owners(text):
    anchor = re.search(r'\n    \{\n      "name": "%s-mounted-tests",\n(?:      .*\n)+?    \},' % prefix, text).group(0)
    added = ""
    for folder, name in zip(folders, names):
        added += anchor.replace(f'"{prefix}-mounted-tests"', f'"{name}"').replace("🥣️mounted/", f"{folder}/")
    return once(text, anchor, anchor + added)


change("📋️build-owners.json", owners)
change("✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/📦️packages/🦀️rust/📜️script.ts", lambda text: once(text, f'"{prefix}-mounted-tests", ', "".join(f'"{each}", ' for each in [f"{prefix}-mounted-tests", *names])))
json.loads(read("📋️build-owners.json", after))

with open(patch, "wb") as sink:
    code = subprocess.run(["diff", "-ruN", "a", "b"], cwd=work, stdout=sink, env=dict(os.environ, LC_ALL="C")).returncode
assert code == 1, code
shutil.rmtree(work)
print(os.path.basename(patch), sum(line.startswith(b"+++ ") for line in open(patch, "rb")), "files")
