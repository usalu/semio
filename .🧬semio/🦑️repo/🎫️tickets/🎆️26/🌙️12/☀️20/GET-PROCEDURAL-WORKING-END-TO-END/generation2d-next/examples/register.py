"""🔌️ Registers the authored examples in one tree: `python3 register.py <treeRoot>` writes modules, Rust tests, catalogue, editor and command."""
import pathlib, sys

sys.path.insert(0, str(pathlib.Path(__file__).parent))
from author import EXAMPLES

root = pathlib.Path(sys.argv[1])
subset = root / "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any"
examples = subset / "📚️examples"
CRATE = "semio_s_artifact_procedural_2d_examples"

TEST = '''#[test]
fn asset_parses_and_wires_every_output() {{
    let text = include_str!("../../🖼️assets/🗣️.dsl.semio");
    let snapshot = semio_s_artifact_procedural_2d_io_text::snapshot::parse_dsl(text).expect("example dsl parses");
    assert_eq!(snapshot.host_snapshot.synapses.iter().filter(|synapse| synapse.to == "preview").count(), {outputs});
    let printed = semio_s_artifact_procedural_2d_io_text::snapshot::print_dsl(&snapshot);
    let reparsed = semio_s_artifact_procedural_2d_io_text::snapshot::parse_dsl(&printed).expect("printed dsl parses");
    assert_eq!(reparsed.host_snapshot, snapshot.host_snapshot);
    reparsed.retire_cold();
    snapshot.retire_cold();
}}

#[test]
fn inference_determinism_law() {{
    use protocol::Inference;
    use semio_s_artifact_procedural_2d_model::inferences::Generation2dInference;

    let text = include_str!("../../🖼️assets/🗣️.dsl.semio");
    let snapshot = semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshotRead::new(semio_s_artifact_procedural_2d_io_text::snapshot::parse_dsl(text).expect("example dsl parses"));
    assert_eq!(Generation2dInference::infer(&snapshot).expect("valid materialized inference fixture"), Generation2dInference::infer(&snapshot).expect("valid materialized inference fixture"));
}}
'''

def module(name):
    return name.replace("-", "_")

def replace(path, old, new):
    text = path.read_text(encoding="utf-8")
    if new in text:
        return
    assert text.count(old) == 1, f"{path}: {old!r}"
    path.write_text(text.replace(old, new), encoding="utf-8")

rows = [("demo", "🎬️")] + [(id, emoji) for id, emoji, *_ in EXAMPLES]
for id, emoji, _, _, author in EXAMPLES:
    path = examples / f"{emoji}{id}/🧪️tests/🧩️example/🦀️.rs"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(TEST.format(outputs=len(author().outputs)), encoding="utf-8")

modules = "".join(f'''#[path = "."]
pub mod {module(id)} {{
    #[path = "{emoji}{id}/🦀️.rs"]
    mod component;
    pub use component::*;
    #[cfg(test)]
    #[path = "{emoji}{id}/🧪️tests/🧩️example/🦀️.rs"]
    mod tests;
}}
''' for id, emoji in rows)
(examples / "🦀️.rs").write_text(f'''//! 📚️ Generation2d bundled examples: one module per authored example document.
extern crate semio_os_kernel as protocol;

{modules}
#[path = "📚️catalogue/🦀️.rs"]
mod catalogue;
pub use catalogue::examples;
''', encoding="utf-8")
(examples / "📚️catalogue").mkdir(exist_ok=True)
listed = "".join(f"        crate::{module(id)}::source(),\n" for id, _ in rows)
(examples / "📚️catalogue/🦀️.rs").write_text(f'''//! 📚️ Ordered catalogue of bundled Generation2d examples.
pub fn examples() -> Vec<semio_plugin::ExampleSource> {{
    vec![
{listed}    ]
}}
''', encoding="utf-8")

replace(subset / "✏️editor/🕹️play-app-editor/🦀️.rs", f"vec![{CRATE}::demo::source()]", f"{CRATE}::examples()")
command = subset / "✏️editor/🎮️commands/🎨️set-active-example"
replace(command / "🦀️.rs", f'''    if example_id == {CRATE}::demo::ID {{
        return semio_s_artifact_procedural_2d_io_text::snapshot::parse_dsl({CRATE}::demo::PRIMARY_TEXT).ok();
    }}
    None
''', f'''    let source = {CRATE}::examples().into_iter().find(|source| source.id() == example_id)?;
    semio_s_artifact_procedural_2d_io_text::snapshot::parse_dsl(&source.document()).ok()
''')
replace(command / "🦀️.rs", "/// 🎨️ Loads the published `demo` document,", "/// 🎨️ Loads a bundled example document,")
test = command / "🧪️tests/🔬️unit/🦀️.rs"
text = test.read_text(encoding="utf-8")
law = f'''
#[test]
fn every_bundled_example_loads_its_document() {{
    let empty = empty_generation2d_snapshot();
    let history = HistoryView::empty();
    let doc = ArtifactView::new(&empty, &history);
    let config = Generation2dConfig::default();
    let cfg = ConfigView {{ snapshot: &config, window: None }};
    for source in {CRATE}::examples() {{
        let emitted = emit(&SetActiveExample {{ example_id: source.id().into() }}, &doc, &cfg).expect("example loads");
        assert!(matches!(emitted.effects.as_slice(), [semio_plugin::Effect::LoadDocument {{ .. }}]), "{{}} rides one load-document effect", source.id());
    }}
}}
'''
if "every_bundled_example_loads_its_document" not in text:
    test.write_text(text + law, encoding="utf-8")
