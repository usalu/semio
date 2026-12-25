import os, re
os.chdir(os.path.expanduser("~/.frz/features1223"))
M = "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model"
A = M + "/🏅️standards/🔖️1/🪆️subsets/✳️any"
E = A + "/✏️editor"
C = E + "/🎮️commands"
N = "semio-s-artifact-bim-model-export-commands"
X = "semio_s_artifact_bim_model_export_commands::editor::bim"
NEW = C + "/📤️export-model/📦️packages/🦀️rust"

def read(p): return open(p, encoding="utf-8").read()
def write(p, s):
    os.makedirs(os.path.dirname(p), exist_ok=True)
    open(p, "w", encoding="utf-8").write(s)
def sub(s, old, new, count=1):
    found = s.count(old)
    assert found == count if count else found > 0, (old, found)
    return s.replace(old, new)

def work(path, name, extra=""):
    s = read(path)
    s = sub(s, "use crate::editor::bim::{BimCommand, BimModelApp};\n", "use crate::editor::bim::{ExportCommands, ExportHost};\n" + extra) if "BimModelApp};" in s else s
    s = s.replace("type App = EditorApp<BimModelApp>;\n\n", "").replace("type App = EditorApp<BimModelApp>;\n", "")
    s = re.sub(r"\bApp\b(?=[>,])", "EditorApp<A>", s)
    s = s.replace("EditorApp<BimModelApp>", "EditorApp<A>")
    s = re.sub(r"(pub struct %s \{\n(?:.*\n)*?)\}\n" % name, r"\1    host: std::marker::PhantomData<fn() -> A>,\n}\n", s, count=1)
    s = sub(s, "pub struct %s {" % name, "pub struct %s<A> {" % name)
    s = sub(s, "impl %s {" % name, "impl<A: ExportHost> %s<A> {" % name)
    s = sub(s, "impl ArtifactCommandWork<EditorApp<A>> for %s {" % name, "impl<A: ExportHost> ArtifactCommandWork<EditorApp<A>> for %s<A> {" % name)
    start = s.index("impl<A: ExportHost> %s<A> {" % name)
    at = s.index("Self {", s.index("pub fn new(", start))
    depth, i = 0, at + 5
    while True:
        depth += {"{": 1, "}": -1}.get(s[i], 0)
        if depth == 0: break
        i += 1
    head = s[:i].rstrip()
    gap = s[len(head):i]
    s = head.rstrip(",") + ", host: Default::default()" + (gap or " ") + s[i:]
    s = s.replace("BimCommand", "A::Command") if False else s
    s = re.sub(r"let BimCommand::(Export\w+)\((\w+)\) = input\.command else", lambda m: "let Some(%s) = input.command.%s() else" % (m[2], snake(m[1])), s)
    s = re.sub(r"matches!\((input\.command|command), BimCommand::(\w+)\((\w+)\) if command\.format == \"gbxml\"\)", lambda m: '%s.%s().is_some_and(|command| command.format == "gbxml")' % (m[1], snake(m[2])), s)
    s = re.sub(r"matches!\((input\.command|command), BimCommand::(\w+)\(_\)\)", lambda m: "%s.%s().is_some()" % (m[1], snake(m[2])), s)
    s = s.replace("command: &BimCommand", "command: &A::Command").replace("command.command_id()", "command.command_tool_id()")
    assert "BimCommand" not in s and "BimModelApp" not in s, (path, [l for l in s.split("\n") if "BimCommand" in l or "BimModelApp" in l])
    write(path, s)

def snake(v): return re.sub(r"(?<!^)(?=[A-Z])", "_", v).lower()

work(C + "/📤️export-model/🦀️.rs", "ModelExportWork")
work(C + "/📤️export-model/🌿️gbxml/🦀️.rs", "GbxmlExportWork")
work(C + "/📄️export-sheets/🦀️.rs", "SheetsExportWork")
work(C + "/📊️export-schedule-csv/🧵️.rs", "ScheduleCsvWork")
work(C + "/🔎️analyse-model/🦀️.rs", "AnalyseWork")

scope = E + "/🖥️play-app/🔄️refresh-scope/🦀️.rs"
s = read(scope)
a = s.index("/// 🧮️ What finished background checks can change")
b = s.index("/// 🧮️ The sections a change dirties")
checked = s[a:b]
s = s[:a] + "pub use %s::refresh_scope::{checked, download};\n\n" % X + s[b:]
a = s.index("/// 📥️ A download changes nothing")
b = s.index("/// 🕹️ A changed selection")
download = s[a:b]
s = s[:a] + s[b:]
write(scope, s)
write(C + "/📤️export-model/📡️scope/🦀️.rs", '''//! 📡️ The refresh scopes the export commands answer with; the editor's `refresh_scope` offers them too.

use semio_framework::kernel::UiDirtyScope;
use semio_plugin::{Effect, Emit};
use semio_s_artifact_bim_model_coordination::editor::bim::panels::coordination;
use semio_s_artifact_bim_model_dispatch_context::editor::bim::panels::diagnostics;
use semio_s_artifact_bim_model_dispatch_context::editor::bim::panels::outliner as outliner_panel;
use semio_s_artifact_bim_model_gestures::editor::bim::panels::{families, properties};
use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::schedule;
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation;
use semio_s_artifact_bim_model_tests::editor::bim::config::BimConfigMutation;

''' + checked + download.rstrip() + "\n")

write(C + "/📤️export-model/🎯️host/🦀️.rs", '''//! 🎯️ What the export commands need of the editor that runs them.

use crate::editor::bim::commands::analyse_model::AnalyseModel;
use crate::editor::bim::commands::export_model::ExportModel;
use crate::editor::bim::commands::export_schedule_csv::ExportScheduleCsv;
use crate::editor::bim::commands::export_sheets::ExportSheets;
use semio_plugin::{ArtifactEditor, NoDraft, NoDraftMutation};
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_s_artifact_bim_model_tests::editor::bim::config::{BimConfig, BimConfigMutation};

/// 🎯️ The command of an editor that offers the export commands.
pub trait ExportCommands {
    /// 🪪️ The tool this command belongs to.
    fn command_tool_id(&self) -> &'static str;
    /// 📤️ The payload of `exportModel`.
    fn export_model(&self) -> Option<&ExportModel>;
    /// 📄️ The payload of `exportSheets`.
    fn export_sheets(&self) -> Option<&ExportSheets>;
    /// 📊️ The payload of `exportScheduleCsv`.
    fn export_schedule_csv(&self) -> Option<&ExportScheduleCsv>;
    /// 🔎️ The payload of `analyseModel`.
    fn analyse_model(&self) -> Option<&AnalyseModel>;
}

/// 🧰️ An editor of building models whose commands include the export commands.
pub trait ExportHost: ArtifactEditor<Snapshot = ModelSnapshot, Mutation = ModelMutation, Config = BimConfig, ConfigMutation = BimConfigMutation, Draft = NoDraft, DraftMutation = NoDraftMutation, Command: ExportCommands> {}

impl<A> ExportHost for A where A: ArtifactEditor<Snapshot = ModelSnapshot, Mutation = ModelMutation, Config = BimConfig, ConfigMutation = BimConfigMutation, Draft = NoDraft, DraftMutation = NoDraftMutation, Command: ExportCommands> {}
''')

# mirrors
mirror = E + "/📦️packages/🦀️rust/🪞️mirror/🦀️.rs"
s = read(mirror)
a = s.index('            #[path = "."]\n            pub mod export_schedule_csv {')
b = s.index("\n        }\n    }\n}", a)
alias = lambda module, types: '            pub mod %s {\n                pub use %s::commands::%s::*;\n' % (module, X, module) + "".join(
    "                /// 🧵️ [`%s`] as this editor runs it.\n                pub type %s = %s::commands::%s::%s<crate::editor::bim::BimModelApp>;\n" % (t, t, X, module, t) for t in types) + "            }"
s = s[:a] + "\n".join([
    "            pub use %s::commands::import_model;" % X,
    alias("analyse_model", ["AnalyseWork"]),
    alias("export_model", ["ModelExportWork", "GbxmlExportWork"]),
    alias("export_schedule_csv", ["ScheduleCsvWork"]),
    alias("export_sheets", ["SheetsExportWork"]),
]) + s[b:]
write(mirror, s)

root = read(E + "/📦️packages/🦀️rust/🦀️.rs").split("\n")
root[0] = "//! 📤️ export-commands of `semio-s-artifact-bim-model`: analysis, import and the exports of the BIM editor."
write(NEW + "/🦀️.rs", "\n".join(root))

def mount(module, path, indent="            "):
    return '%s#[path = "."]\n%spub mod %s {\n%s    #[path = "%s"]\n%s    mod component;\n%s    pub use component::*;\n%s}\n' % (indent, indent, module, indent, path, indent, indent, indent)
write(NEW + "/🪞️mirror/🦀️.rs", '''//! 🪞️ The mirrored module nest of this crate, kept out of the lib root so the root stays pure wiring.

#[path = "."]
pub mod editor {
    #[path = "."]
    pub mod bim {
        #[path = "../../../🎯️host/🦀️.rs"]
        mod host;
        pub use host::*;
''' + mount("refresh_scope", "../../../📡️scope/🦀️.rs", "        ") + '''        #[path = "."]
        pub mod commands {
''' + "".join([
    mount("export_model", "../../../🦀️.rs"),
    mount("export_sheets", "../../../../📄️export-sheets/🦀️.rs"),
    mount("export_schedule_csv", "../../../../📊️export-schedule-csv/🦀️.rs"),
    mount("analyse_model", "../../../../🔎️analyse-model/🦀️.rs"),
    mount("import_model", "../../../../📥️import-model/🦀️.rs"),
]) + "        }\n    }\n}\n")

# editor component
comp = E + "/🦀️.rs"
s = read(comp)
s = sub(s, "use semio_s_artifact_bim_model_dispatch_context::editor::bim::dispatch_context::BimDispatchCtx;\n", "use semio_s_artifact_bim_model_dispatch_context::editor::bim::dispatch_context::BimDispatchCtx;\nuse %s::ExportCommands;\n" % X)
rows = "".join('''
    fn %s(&self) -> Option<&%s::%s> {
        match self {
            Self::%s(payload) => Some(payload),
            _ => None,
        }
    }
''' % (m, m, t, t) for m, t in [("export_model", "ExportModel"), ("export_sheets", "ExportSheets"), ("export_schedule_csv", "ExportScheduleCsv"), ("analyse_model", "AnalyseModel")])
s = sub(s, "bim_command_table!(tool_roster);\n", '''bim_command_table!(tool_roster);

impl ExportCommands for BimCommand {
    fn command_tool_id(&self) -> &'static str {
        self.command_id()
    }
''' + rows + "}\n")
write(comp, s)

# manifests
bim = read(E + "/📦️packages/🦀️rust/Cargo.toml")
move = read(C + "/🪜️move-storey/📦️packages/🦀️rust/Cargo.toml")
moved = dict(l.split(" = ", 1) for l in move.split("[features]")[0].split("[dependencies]\n")[1].split("\n") if " = " in l)
moved.update({k + ".workspace": "true" for k in []})
own = dict(l.split(" = ", 1) for l in bim.split("[features]")[0].split("[dependencies]\n")[1].split("\n") if " = " in l)
framework = ["semio-framework", "semio-framework-async", "semio-framework-dsl-record", "semio-framework-dsl-record-derive", "semio-framework-io-base64", "semio-os-kernel", "semio-framework-pack", "semio-framework-pack-json", "semio-plugin", "semio-framework-schema", "semio-ui-locale", "semio-framework-value", "semio-framework-value-derive"]
crates = ["authored", "coordination", "dispatch-context", "examples", "family-tests", "gestures", "ifc", "incremental-tests", "inferences", "io", "kit", "mut-any-190", "schema", "sheets", "snapshot", "svg", "tests", "tests-5"]
deps = ["semio-framework-job.workspace = true"] + ["%s = %s" % (k, moved[k]) for k in framework]
paths = {}
for c in crates:
    k = "semio-s-artifact-bim-model-" + c
    rel = re.search(r'path = "([^"]+)"', own[k])[1]
    paths[k] = os.path.relpath(os.path.join(E + "/📦️packages/🦀️rust", rel), NEW)
    deps.append('%s = { path = "%s" }' % (k, paths[k]))
deps.append("semio-s-artifact-stdio-contract = { workspace = true }")
features = ["semio-plugin/artifact-app-testing"] + [k + "/testkit" for k in paths]
head = move.split("[dependencies]")[0].replace("semio-s-artifact-bim-model-move-storey", N).replace("bim-model: move-storey", "bim-model: export-commands")
write(NEW + "/Cargo.toml", head + "[dependencies]\n" + "\n".join(deps) + "\n\n[features]\ntestkit = [%s]\n" % ", ".join('"%s"' % f for f in features))

for manifest in [E + "/📦️packages/🦀️rust/Cargo.toml", M + "/📦️packages/🦀️rust/Cargo.toml", M + "/🏅️standards/🔖️1/📦️packages/🦀️rust/Cargo.toml"]:
    s = read(manifest)
    path = os.path.relpath(NEW, os.path.dirname(manifest))
    for line in re.findall(r"^semio-s-artifact-bim-model-move-storey = .*$", s, re.M):
        mine = '%s = { path = "%s"%s }' % (N, path, ', features = ["testkit"]' if "features" in line else "")
        s = s.replace(line + "\n", line + "\n" + mine + "\n", 1)
    s = sub(s, '"semio-s-artifact-bim-model-move-storey/testkit"', '"semio-s-artifact-bim-model-move-storey/testkit", "%s/testkit"' % N)
    write(manifest, s)

script = M + "/📦️packages/🦀️rust/📜️script.ts"
write(script, sub(read(script), '"semio-s-artifact-bim-model-bim", ', '"semio-s-artifact-bim-model-bim", "%s", ' % N))

oracle = A + "/🔮️oracles/🔣️.json"
s = read(oracle)
at = s.index('      "package": "semio-s-artifact-bim-model-move-storey",')
a = s.rindex("    {\n", 0, at)
b = s.index("    },\n", at) + 7
row = s[a:b]
write(oracle, s[:b] + row.replace("semio-s-artifact-bim-model-move-storey", N).replace("🪜️move-storey", "📤️export-model") + s[b:])
