"""📦️ Compiles the real asset command file and terminology with plain rustc against stubs of the app framework, and runs the
refusal wording law. Needs `typecheck-crates.py TRIPLE semio-ui-locale semio-framework-mesh-engine --link` to have run."""
import glob, os, re, subprocess, sys

TICKET = os.path.dirname(os.path.abspath(__file__))
ROOT = TICKET.split(os.sep + ".🧬semio" + os.sep)[0]
LINK = os.path.join(TICKET, "🗑️generated", "typecheck", "aarch64-apple-darwin-link")
RUSTC = os.path.expanduser("~/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc")
EDITOR = os.path.join(ROOT, "✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor")
target = os.path.join(TICKET, "🗑️generated", "model-import")
os.makedirs(target, exist_ok=True)

with open(os.path.join(EDITOR, "🎮️commands/📦️asset/🦀️.rs")) as handle:
    source = handle.read()
source = re.sub(r"(?m)^\s*#\[(derive|dsl|value)\b.*\]\n", "\n", source)
source = source.replace('"🚚️interchange/🦀️.rs"', '"%s"' % os.path.join(EDITOR, "🎮️commands/📦️asset/🚚️interchange/🦀️.rs")).replace("//! ", "// ")
source = re.sub(r"(?m)^use semio_framework_value_derive.*\n", "", source)
asset = os.path.join(target, "asset.rs")
with open(asset, "w") as handle:
    handle.write(source)
with open(os.path.join(EDITOR, "🎮️commands/📦️asset/🧪️tests/🔬️unit/🦀️.rs")) as handle:
    law = handle.read()
law = law[law.index("fn every_refusal_is_worded"):]

mutations = ["change_asset_url:ChangeAssetUrl{id: String, new_url: String}", "create_asset:CreateAsset{asset: crate::ShootingAsset, index: Option<usize>}", "delete_asset:DeleteAsset{id: String}", "rename_asset:RenameAsset{id: String, new_name: String}", "set_active_asset:SetActiveAsset{asset_id: Option<String>}"]
modules, variants = "", ""
for entry in mutations:
    module, item = entry.split(":", 1)
    name, fields = item.split("{", 1)
    modules += "pub mod %s { pub struct %s { %s } }\n" % (module, name, ", ".join("pub " + field.strip() for field in fields.rstrip("}").split(",")))
    variants += "%s(crate::mutations::%s::%s), " % (name, module, name)

crate = '''extern crate self as semio_plugin;
extern crate self as semio_framework;
extern crate self as store;
#[derive(Clone, Debug)] pub struct RequestId(pub u64);
#[derive(Debug)] pub enum Effect { Notify { message: String }, RequestFileOpen { max_file_bytes: Option<u32>, req: RequestId, accept: String, read_as: Option<String>, import_action: String, multiple: bool, args: Option<semio_framework_value::DslValue> } }
pub struct Emit<M, C> { pub artifact_mutations: Vec<M>, pub config_mutations: Vec<C>, pub effects: Vec<Effect> }
impl<M, C> Default for Emit<M, C> { fn default() -> Self { Self { artifact_mutations: Vec::new(), config_mutations: Vec::new(), effects: Vec::new() } } }
impl<M, C> Emit<M, C> { pub fn effect(effect: Effect) -> Self { Self { effects: vec![effect], ..Self::default() } } pub fn mutations(mutations: Vec<M>) -> Self { Self { artifact_mutations: mutations, ..Self::default() } } }
pub struct FaultOrigin; impl FaultOrigin { #[allow(non_upper_case_globals)] pub const App: Self = Self; }
pub struct FaultCode; impl FaultCode { pub fn new(_: &str) -> Self { Self } }
#[derive(Debug)] pub struct Fault; impl Fault { pub fn new(_: FaultOrigin, _: FaultCode, _: impl Into<String>) -> Self { Self } }
pub struct ViewModel;
pub struct ArtifactView<'a, T> { pub snapshot: &'a T }
pub type ConfigView<'a, T> = ArtifactView<'a, T>;
pub fn resolve_labels<T: 'static>(_: &ViewModel) -> &'static T { let labels: &'static dyn std::any::Any = &crate::editor::shooting::terminology::ShootingLabels::NATIVE_EN; labels.downcast_ref::<T>().expect("labels") }
pub mod os_store { pub mod one_item { pub const ARTIFACT_STORE_OPERATION_MAXIMUM_BYTES: usize = 262_144; } }
#[derive(Clone)] pub struct ShootingAsset { pub id: String, pub name: String, pub url: String, pub format: String, pub origin: [f64; 3], pub orientation: Option<[f64; 4]>, pub scale: Option<[f64; 3]> }
pub struct ShootingSnapshot { pub assets: Vec<ShootingAsset>, pub active_asset_id: String }
pub fn active_asset(snapshot: &ShootingSnapshot) -> Option<&ShootingAsset> { snapshot.assets.first() }
pub fn next_shooting_id(prefix: &str) -> String { prefix.to_string() }
pub mod mutations {
%s}
pub mod standards { pub mod v1 { pub mod subsets { pub mod any { pub mod schema { pub mod mutations { pub enum ShootingMutation { %s} } } } } } }
pub mod editor { pub mod shooting {
    pub mod config { pub struct ShootingConfig { pub fit_revision: u64 } pub struct SetFitRevision { pub value: u64 } pub enum ShootingConfigMutation { SetFitRevision(SetFitRevision) } }
    #[path = "%s"] pub mod terminology;
    pub mod ui_helpers_and_io { pub struct ShootingDispatchCtx { pub view: Option<std::sync::Arc<semio_plugin::ViewModel>> } }
    pub mod commands { pub mod shot { pub fn fresh_id<'a>(prefix: &str, _: impl Iterator<Item = &'a str> + Clone) -> String { prefix.to_string() } } #[path = "%s"] pub mod asset; }
} }
#[cfg(test)]
mod law {
    use crate::editor::shooting::commands::asset::*;
    use crate::editor::shooting::config::ShootingConfig;
    use crate::editor::shooting::ui_helpers_and_io::ShootingDispatchCtx;
    #[test]
    fn a_kept_model_passes_and_a_stated_refusal_changes_nothing() {
        let (snapshot, config) = (crate::ShootingSnapshot { assets: Vec::new(), active_asset_id: String::new() }, ShootingConfig { fit_revision: 0 });
        let run = |payload: String, name: &str| {
            let mut ctx = ShootingDispatchCtx { view: Some(std::sync::Arc::new(crate::ViewModel)) };
            let command = import_asset::ImportAsset { payload, name: Some(name.into()) };
            import_asset::handle(&command, &crate::ArtifactView { snapshot: &snapshot }, &crate::ArtifactView { snapshot: &config }, &mut ctx).expect("handled")
        };
        let notices = |effects: &[crate::Effect]| effects.iter().map(|effect| match effect { crate::Effect::Notify { message } => message.clone(), other => panic!("{other:?}") }).collect::<Vec<_>>();
        let url = format!("semio-blob:{}:40000000b", "0a".repeat(32));
        let kept = run(url.clone(), "tower.stl");
        let Some(crate::standards::v1::subsets::any::schema::mutations::ShootingMutation::CreateAsset(created)) = kept.artifact_mutations.first() else { panic!("no asset") };
        assert_eq!((created.asset.name.as_str(), created.asset.url.as_str(), created.asset.format.as_str()), ("tower", url.as_str(), "glb"));
        let said = notices(&kept.effects);
        assert!(said.len() == 2 && said[0].contains("tower") && said[1].contains("millimetres"), "{said:?}");
        for (statement, words) in [("malformed:2", "line 2"), ("external:tri.bin", "tri.bin"), ("empty", "no surfaces"), ("too-large", "128 MiB"), ("unsupported", "not a model"), ("malformed", "damaged")] {
            let refused = run(format!("semio-refused:{statement}"), "part.obj");
            assert!(refused.artifact_mutations.is_empty() && refused.config_mutations.is_empty());
            assert!(notices(&refused.effects).iter().any(|message| message.contains(words) && message.contains("part.obj")), "{statement}");
        }
    }
    #[test]
    %s
}
''' % (modules, variants, os.path.join(EDITOR, "🗣️terminology/🦀️.rs"), asset, law)
main = os.path.join(target, "command.rs")
with open(main, "w") as handle:
    handle.write(crate)

deps = os.path.join(LINK, "target", "deps")
command = [RUSTC, "--edition=2024", "--test", "--crate-name", "command", main, "-o", os.path.join(target, "command"), "-A", "warnings", "-L", "dependency=" + deps, "-L", "dependency=" + os.path.join(LINK, "host", "deps")]
for name in ["semio_framework_mesh_engine", "semio_framework_pack_json", "semio_framework_value", "semio_ui_locale", "serde_json", "protocol=replication"]:
    library, _, alias = name.partition("=")
    command += ["--extern", "%s=%s" % (alias or library, max(glob.glob(os.path.join(deps, "lib%s-*.rlib" % library)), key=os.path.getmtime))]
subprocess.run(command, check=True)
sys.exit(subprocess.run([os.path.join(target, "command")]).returncode)
