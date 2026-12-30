import pathlib, re, sys
S = pathlib.Path(sys.argv[1]); H = "🧰️framework/🛍️products/🦑️repo/🔨️modules/"
C = S / "changes-slot/conflicts" / H; T = S / "tree" / H
part = re.compile(r"<<<<<<< now\n(.*?)\|\|\|\|\|\|\| base\n(.*?)=======\n(.*?)>>>>>>> mine\n", re.S)
def solve(name, *answers):
    text = (C / name).read_text(encoding="utf8"); answers = iter(answers)
    text, count = part.subn(lambda hit: (lambda a: a(hit[1], hit[3]) if callable(a) else a)(next(answers)), text)
    assert next(answers, None) is None and "<<<<<<<" not in text, name
    (T / name).write_text(text, encoding="utf8"); print("solved", count, name)
both = lambda now, mine: now + mine
mine_ = lambda now, mine: mine
DOWN = ('"workspace dashboard is shutting down"', 'FAULTS.fault("dashboard.daemon.shutting-down")')
said = lambda now, mine: now.replace(*DOWN)
solve("🎛️dashboard/🌀️daemon/🧠️supervisor/🦀️.rs", lambda now, mine: now.split("\n")[0] + "\n" + mine, said, said)
solve("🎛️dashboard/🌀️daemon/👥️clients/🦀️.rs", "    Handover(u32),\n    Rejected(ErrorCode, Fault),\n",
      lambda now, mine: "".join(now.splitlines(True)[:4]) + mine)
solve("📚️library/🧼️workspace-cleanup/🎮️command/🦀️.rs", '                if !dry { semio_framework_repo_removal_door::remove_dir_all(&directory, "workspace-cleanup").map_err(|error| Stop::Failed(FAULTS.fault("repo.cleanup.file-failed").with("path", directory.display()).with("error", error)))?; }\n')
solve("⌨️cli/📦️packages/🦀️rust/Cargo.toml", both)
solve("🎛️dashboard/🎛️console/🛂️gateway/🗂️plane/🦀️.rs", lambda now, mine: "use crate::FAULTS;\n" + now)
solve("🎛️dashboard/🎛️console/🛂️gateway/📋️tasks/🦀️.rs",
      lambda now, mine: now.replace('"the daemon did not stop in time / der Daemon hat nicht rechtzeitig beendet"', 'FAULTS.fault("dashboard.gateway.daemon-stop-late")'),
      lambda now, mine: now.replace('"id is required / id fehlt"', 'FAULTS.fault("dashboard.gateway.id-missing")'))
solve("📚️library/🏗️build/🎚️mode/🦀️profile/🦀️.rs", mine_)
solve("📚️library/🏗️build/⌨️command/🦀️cargo/📥️request/🧪️tests/🦀️.rs", mine_)
N = "📚️library/🏃️process/🦀️cargo/🛤️native/"
for name in ["📚️library/🧼️workspace-cleanup/", N + "🖼️image-shards/", N + "🛤️lanes/", N + "🌱️seeded-lane/"]: solve(name + "📦️packages/🦀️rust/Cargo.toml", lambda now, mine: mine + now)
G = T / "📚️library/🏗️build/🕸️graph"
OUT = 'semio-framework-repo-outcome = { path = "../../../../../../⌨️cli/🚥️outcome/📦️packages/🦀️rust" }\n'
def edit(path, old, new):
    text = path.read_text(encoding="utf8"); assert text.count(old) == 1, (path, old); path.write_text(text.replace(old, new), encoding="utf8")
for crate in ["🧱️native-stage", "🎯️input-precision", "🚚️input-inference"]:
    edit(G / crate / "📦️packages/🦀️rust/Cargo.toml", "\n[dependencies]\n", "\n[dependencies]\n" + ("" if crate == "🧱️native-stage" else "") + OUT)
edit(G / "🧱️native-stage/🦀️.rs", "pub mod native;\n", 'pub mod native;\n\nuse semio_framework_repo_outcome::Phrases;\n\n/// 📖️ The sentences of every graph reason, the same table the producer and its TypeScript readers use.\npub static FAULTS: Phrases = Phrases::new(include_str!("../🏭️native-producer/📖️texts/🔣️.json"));\n')
edit(G / "🎯️input-precision/🦀️.rs", "use crate::FAULTS;\n", "use semio_framework_repo_graph_native_stage::FAULTS;\n")
edit(G / "🚚️input-inference/🦀️.rs", "use crate::FAULTS;\n", "use semio_framework_repo_graph_native_stage::FAULTS;\n")
