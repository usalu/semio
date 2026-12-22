from pathlib import Path

repo = Path.cwd()
decoder = repo / "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/🦴️glb-decode"
output = Path(__file__).parent / "🗑️generated/glb-schema-harness.rs"
modules = [
    ("lexer", "🔤️json-lexer-and-schema-types/🦀️.rs"),
    ("schema", "🗃️schema-output-and-cursor-state/🦀️.rs"),
    ("tokens", "🧮️schema-token-application/🦀️.rs"),
    ("finish", "🏁️schema-finishing-and-plan-types/🦀️.rs"),
    ("plan", "📐️instance-plan-math-and-outline/🦀️.rs"),
    ("lines", "📏️line-primitives/🦀️.rs"),
]
layers = repo / "🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🗃️model/🏷️source-layers/🦀️.rs"
source = '''extern crate self as semio_framework_async_slots;
extern crate self as infinite_world;
#[path = "LAYERS"] pub mod world;
pub fn boxed_fixed_slots<T, const N: usize>(mut f: impl FnMut() -> T) -> Box<[T; N]> { Box::new(std::array::from_fn(|_| f())) }
mod outer {
    pub struct RendererAssetPageCursor;
    impl RendererAssetPageCursor {
        fn new() -> Self { Self }
        fn read_byte(&mut self, _: &mut RendererAssetFetchOwner) -> Result<Option<u8>, &'static str> { Ok(None) }
    }
    pub struct RendererAssetFetchOwner;
    impl RendererAssetFetchOwner { fn received_bytes(&self) -> usize { 0 } }
    const RENDERER_ASSET_PARSE_BLOCK_BYTES: usize = 1024;
    mod glb {
        use super::*;
        use std::collections::{BTreeMap, HashMap};
        use infinite_world::world::World3dEdgeLayer;
        fn glb_texture_wrap(v: u16) -> Result<(), &'static str> { matches!(v, 33071 | 10497 | 33648).then_some(()).ok_or("wrap") }
        fn glb_mag_filter(v: Option<u16>) -> Result<(), &'static str> { matches!(v, None | Some(9729 | 9728)).then_some(()).ok_or("mag") }
        fn glb_min_filter(v: Option<u16>) -> Result<(), &'static str> { matches!(v, None | Some(9729 | 9728 | 9984 | 9985 | 9986 | 9987)).then_some(()).ok_or("min") }
'''
for name, path in modules:
    source += f'#[path = "{decoder / path}"] mod {name};\n'
    if name == "lexer":
        source += "use lexer::*;\n"
    elif name == "schema":
        source += "use schema::*;\n"
    elif name == "finish":
        source += "use finish::*;\n"
    elif name == "lines":
        source += "use lines::*;\n"
    elif name == "plan":
        source += "use plan::{glb_oriented_index, glb_reflected, GlbOutlineAccumulator};\n"
source += '''struct GlbMaterializeCursor;
impl GlbMaterializeCursor { fn new(_: GlbSchemaOutput) -> Self { Self } }
    }
}
'''
output.write_text(source.replace('LAYERS', str(layers)))
print(output)
