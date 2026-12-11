/** 🧪️ Exercises the source index and shared tests with a small native stand-in for the paged value type. */
import assert from "node:assert/strict";
import { resolve, dirname } from "node:path";

const canvas = resolve(process.argv[2]);
const generated = resolve(process.argv[3]);
const interaction = canvas.split("/🎭️modes/")[0] + "/🕹️interaction/🎯️points/🦀️.rs";
const parserSource = await Bun.file(interaction).text();
const parser = parserSource.match(/pub fn parse_point_id\([^]*?\n\}/u)?.[0];
assert(parser);
const helper = dirname(canvas) + "/🎯️point-preview/🦀️.rs";
const source = `
extern crate self as semio_s_artifact_draw_drawing_geometry;
extern crate self as semio_s_artifact_draw_drawing_editor_interaction;
extern crate self as semio_s_artifact_draw_drawing_transform;
pub mod editing {
    #[derive(Copy, Clone, Debug, PartialEq)]
    pub enum PathPoint { Anchor, Control1, Control2 }
    pub struct PathPointRef { pub index: usize, pub point: PathPoint }
}
pub mod points {
    use crate::editing::PathPoint;
    pub struct PointSelectionRef<'a> {
        pub layer_id: &'a str, pub geometry: &'a str, pub index: usize, pub point: PathPoint,
    }
    ${parser}
}
pub mod drag_path_points {
    pub mod mutation {
        use crate::editing::PathPoint;
        pub struct Text(Vec<String>);
        impl From<&str> for Text {
            fn from(s: &str) -> Self {
                if s.is_empty() { Self(Vec::new()) }
                else if s.len() > 256 { let split = s.char_indices().nth(32).unwrap().0; Self(vec![s[..split].into(), s[split..].into()]) }
                else { Self(vec![s.into()]) }
            }
        }
        impl Text {
            pub fn chunks(&self) -> impl ExactSizeIterator<Item = &str> { self.0.iter().map(String::as_str) }
            pub fn to_string_owner(&self) -> String { self.0.concat() }
        }
        pub struct DrawingPathPointTarget { pub layer_id: Text, pub index: usize, pub point: PathPoint }
    }
}
#[path = "${helper.replaceAll("\\", "/")}"]
mod point_preview;

#[test]
fn overlay_selected_geometry_can_be_borrowed_temporarily() {
    let ids = [format!("layer:{}:3:anchor", "a".repeat(64))];
    let index = point_preview::SelectedPoints::new(&ids);
    let selected = index.for_layer("layer");
    let geometry = selected.map(|_| "a".repeat(64));
    let contains = |index, point: editing::PathPoint| {
        selected.zip(geometry.as_deref()).is_some_and(|(points, id)| points.contains(&(id, index, point as u8)))
    };
    assert!(contains(3, editing::PathPoint::Anchor));
    assert!(!contains(3, editing::PathPoint::Control1));
}
`;
const rustup = Bun.which("rustup");
assert(rustup);
const compiler = Bun.spawnSync([rustup, "which", "rustc"]);
assert.equal(compiler.exitCode, 0, compiler.stderr.toString());
const rustc = compiler.stdout.toString().trim();
const harness = resolve(generated, "point-preview-harness.rs");
const binary = resolve(generated, process.platform === "win32" ? "point-preview-harness.exe" : "point-preview-harness");
await Bun.write(harness, source);
for (const argv of [[rustc, "--edition=2024", "-Zparse-crate-root-only=yes", "--crate-type=lib", canvas], [rustc, "--edition=2024", "--test", harness, "-o", binary], [binary]]) {
    const process = Bun.spawn(argv, { stdout: "inherit", stderr: "inherit" });
    assert.equal(await process.exited, 0, argv[0]);
}
