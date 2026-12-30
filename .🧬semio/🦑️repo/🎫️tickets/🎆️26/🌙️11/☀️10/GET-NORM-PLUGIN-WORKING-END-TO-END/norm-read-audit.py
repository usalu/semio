"""🕵️ Runs the read audit of rustB-read-audit.patch over one norm, without installing it: norm-crate-tests.py with one test added, in the scratch copy only, to the unit tests that hold the norm's incremental laws; the audit code and the body of the law come from the patched compliance files.
A file `full` in the scratch folder lifts the time bounds of the law and of the run.
usage (through norm-read-audit.sh): norm-read-audit.py <scratch folder> <norm> libraries <crate> | tests <crate> | booking <crate> | crate
`crate` prints the crate whose tests hold the laws. The findings go to 🗑️generated/rustB-read-audit-<norm>.txt, one line per unit, leaf path and document: unit, document, path, value, the value that changed the result."""
import collections, glob, os, re, subprocess, sys, tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
SCRATCH, NORM, STAGE, *REST = sys.argv[1:]
TRACKER = "✏️s/🔌️plugins/📕️norm/⚖️compliance/⚡️incremental-evaluation/"
ARTIFACTS = HERE.split("/.🧬semio/")[0] + "/✏️s/🔌️plugins/📕️norm/🗿️artifacts"
FOUND = f"{HERE}/🗑️generated/rustB-read-audit-{NORM}.txt"
[INSTANTIATION] = [path for path in glob.glob(f"{ARTIFACTS}/*{NORM}/**/🧮️incremental/🧪️tests/🔬️unit/🦀️.rs", recursive=True) if "incremental_laws!" in open(path).read()]
LAW_CRATE = "editor-family" if glob.glob(f"{ARTIFACTS}/*{NORM}/**/✏️editor/🧩️family/🦀️.rs", recursive=True) and "incremental" in open(glob.glob(f"{ARTIFACTS}/*{NORM}/**/✏️editor/🧩️family/🦀️.rs", recursive=True)[0]).read() else "editor"
if STAGE == "crate": print(LAW_CRATE); sys.exit()


def patched():
    """🩹️ The two patched compliance files, as `git apply` makes them from live in a folder of their own."""
    with tempfile.TemporaryDirectory(dir=SCRATCH) as folder:
        for name in ("🔍️read-tracker/🦀️.rs", "🧪️laws/🦀️.rs", "🧪️tests/🔬️unit/🦀️.rs"):
            target = os.path.join(folder, TRACKER + name)
            os.makedirs(os.path.dirname(target))
            with open(target, "wb") as copy: copy.write(open(os.path.join(HERE.split("/.🧬semio/")[0], TRACKER + name), "rb").read())
        installed = "\nfn turns(" in open(os.path.join(folder, TRACKER + "🔍️read-tracker/🦀️.rs"), encoding="utf-8").read()
        if not installed: subprocess.run(["git", "apply", HERE + "/rustB-read-audit.patch"], cwd=folder, check=True)
        return [open(os.path.join(folder, TRACKER + name), encoding="utf-8").read() for name in ("🔍️read-tracker/🦀️.rs", "🧪️laws/🦀️.rs")]


def added(source):
    """🧪️ The test that is added to the unit tests: the patched audit as a private module and the body of the patched law, which also writes down every single finding."""
    tracker, laws = patched()
    code = tracker[tracker.index("\nfn leaf_paths(") :]
    noted = 'audit.undeclared[index].push(path.clone());\n                    note(&units[index].id, &path, held, &candidate);'
    assert "audit.undeclared[index].push(path.clone());" in code
    code = code.replace("audit.undeclared[index].push(path.clone());", noted)
    body = re.search(r"fn every_unit_declares_all_it_reads\(\) \{\n(.*?)\n        \}\n\n        #\[test\]", laws, re.S)[1]
    body = body.replace("$crate::incremental_evaluation::{", "code::{").replace("$crate::incremental_evaluation::", "code::").replace("$documents", source["documents"]).replace("$source", source["source"])
    body = body.replace("UnitSource};", "};\n            use semio_s_plugin_norm_compliance::incremental_evaluation::UnitSource;").replace(", };", "};")
    body = body.replace("for document in documents {", "for (number, document) in documents.into_iter().enumerate() {\n                code::DOCUMENT.store(number, std::sync::atomic::Ordering::Relaxed);")
    body = body.replace("code::with_every_collection", "code::with_every_collection").replace("code::with_distinct_rows", "with_distinct_rows")
    return f"""
mod rustb_audit {{
    #[allow(unused_imports)]
    use super::*;

    mod code {{
        use semio_framework_value::{{DslValue, FromValue, Number, ToValue}};
        #[allow(unused_imports)]
        use semio_s_plugin_norm_compliance::incremental_evaluation::{{read_hash_of, CheckUnit, UnitId}};
        use std::collections::{{HashMap, HashSet}};

        pub static DOCUMENT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

        fn note(unit: &UnitId, path: &str, held: &DslValue, candidate: &DslValue) {{
            use std::io::Write;
            let line = format!("{{:?}}\\t{{}}\\t{{path}}\\t{{held:?}}\\t{{candidate:?}}\\n", unit.0, DOCUMENT.load(std::sync::atomic::Ordering::Relaxed));
            let _ = std::fs::OpenOptions::new().create(true).append(true).open({'"' + SCRATCH + "/findings" + '"'}).and_then(|mut file| file.write_all(line.as_bytes()));
        }}
{code}
    }}

    #[test]
    fn every_unit_declares_all_it_reads() {{
{body}
    }}
}}
"""


wrapper = open(HERE + "/norm-crate-tests.py", encoding="utf-8").read()
definitions, rest = wrapper.split("\nmemory = Memory()\n")
sys.argv = ["norm-crate-tests.py", SCRATCH, NORM, STAGE, *REST]
exec(compile(definitions, HERE + "/norm-crate-tests.py", "exec"))
PEAKS = HERE + "/🗑️generated/rustB-read-audit-memory.json"
NEEDED = ("semio-framework-value", "semio-framework-pack-json")
gathered, adapted_by_base, opened_by_base = data, Builder.adapted, workspace


def workspace(base, named):
    """✂️ The norm's crates without their integration tests, which hold no law."""
    names, checker = opened_by_base(base, named)
    for crate in checker.crates.values(): crate.tests = []
    return names, checker


if os.path.isfile(SCRATCH + "/full"): os.environ["SEMIO_READ_AUDIT_FULL"], LIMIT = "1", 10**9


def data():
    base = gathered()
    name = os.path.relpath(INSTANTIATION, HERE.split("/.🧬semio/")[0])
    text = open(os.path.join(TREE, name), encoding="utf-8").read()
    source = re.search(r"incremental_laws!\(source = (?P<source>[\w:]+),.*?documents = (?P<documents>.*?)\);\s*$", text, re.M)
    assert source, "no laws in the copy of " + name
    with open(os.path.join(TREE, name), "a", encoding="utf-8") as copy: copy.write(added(source.groupdict()))
    return base


class Audited(Builder):
    def adapted(self, command, kind, name):
        for package in NEEDED if kind != "lib" else ():
            file, called = self.libraries.library(package), package.replace("-", "_")
            assert file, "the build folder holds no library " + package
            if not any(part.startswith(called + "=") for part in command): command = command + ["--extern", f"{called}={file}", "-L", "dependency=" + os.path.dirname(file)]
        return adapted_by_base(self, command, kind, name)


Builder = Audited
if STAGE == "libraries":
    libraries_init = Libraries.__init__

    def initialised(self):
        libraries_init(self)
        for package in NEEDED: self.library(package)

    Libraries.__init__ = initialised


ran = executed


def executed(name, folder, filters):
    """🖨️ Prints what the audit said about the run; the next program overwrites the output."""
    text, code, seconds = ran(name, folder, filters)
    for line in re.findall(r"(?:read audit of \S+: \d+ documents.*|read audit of \S+, leaves.*|^  \d+ .*)", text, re.M): print(line[:1500])
    panic = re.search(r"panicked at .*(?:\n.*){0,6}", text)
    if panic: print(panic[0][:1500])
    return text, code, seconds


def reported():
    """📋️ The findings of the run, kept in the ticket and printed once per unit and path."""
    if not os.path.isfile(SCRATCH + "/findings"): return
    lines = open(SCRATCH + "/findings", encoding="utf-8").read().splitlines()
    with open(FOUND, "w", encoding="utf-8") as kept: kept.write("\n".join(dict.fromkeys(lines)) + "\n")
    seen = collections.defaultdict(list)
    for line in lines:
        unit, document, path, held, candidate = line.split("\t")
        seen[unit, re.sub(r"(?<=\.)\d+(?=\.|$)", "*", path)].append((document, path, held, candidate))
    print(f"{len(seen)} findings (unit and path), {len(lines)} lines in {FOUND.split('/')[-1]}")
    for (unit, pattern), [(document, path, held, candidate), *others] in list(seen.items())[:120]:
        print(f"{unit} reads {pattern} | document {document}: {path} {held} -> {candidate} | {len(others) + 1}x")



memory = Memory()
try:
    if STAGE == "tests":
        try: tests_stage()
        finally:
            reported()
    else: {"libraries": libraries_stage, "booking": lambda: print(booking(REST[0])), "more": lambda: noted(REST[0], int(int(REST[1]) * 1.3))}[STAGE]()
except Stopped as reason: print(f"NO RESULT: {reason}"); sys.exit(3)
