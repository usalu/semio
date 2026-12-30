/** 🎯️ Checks the actual native component-address resolver against Lowpoly's neutral two-instance highlight fixture. */
import assert from "node:assert/strict";
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { Database } from "bun:sqlite";

type Fixture = {
  instances: { id: string; meshId: string; interactionId: string }[];
  cases: { mode: string; targets: string[]; active: string }[];
};

const root = "🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🧩️components";
const fixture = await Bun.file("🧰️framework/🔨️modules/🖱️ui/🎬️scene/🧪️tests/🎯️component-highlights/🔣️.json").json() as Fixture;
const overlay = await Bun.file(join(root, "🫧️face-overlay-and-fit", "🦀️.rs")).text();
const addresses = await Bun.file(join(root, "🪄️placeholder-mesh-and-gumball", "🦀️.rs")).text();
const start = addresses.indexOf("pub const WORLD_COMPONENT_TARGET_BYTE_CAPACITY");
const end = addresses.indexOf("    pub fn matches_registry", start);
const resolve = overlay.match(/pub fn world_component_preview_target<'a>[^]*?\n\}/u)?.[0];
assert(start >= 0 && end > start && resolve);

const model = new Database(":memory:");
model.exec("CREATE TABLE instances (physical TEXT, address TEXT PRIMARY KEY)");
for (const instance of fixture.instances) model.run("INSERT INTO instances VALUES (?,?)", [instance.id, instance.interactionId]);
const identify = model.query<{ physical: string }, [string]>("SELECT physical FROM instances WHERE address = ?");
const literal = (text: string) => JSON.stringify(text);
const testCases = fixture.cases.flatMap(({ mode, targets }) => targets.map(target => {
  const match = /^(.*)\.(?:vertex|edge|face)\.(\d+)$/u.exec(target);
  assert(match);
  const object = identify.get(match[1]!);
  assert(object);
  return `assert_eq!(world_component_preview_target(&scene, ${literal(target)}, ${literal(mode)}), Some((${literal(object.physical)}, ${Number(match[2])})));`;
})).join("\n");
model.close();

const source = `
use std::collections::BTreeMap;
const WORLD_INTERACTION_ID_BYTE_CAPACITY: usize = 256;
#[derive(Clone, Copy, PartialEq)]
pub enum Mesh3dField { VertexIds, EdgeIds, FaceIds }
#[derive(Clone, Copy, PartialEq)]
pub struct ComponentSource3d(u8, u8);
impl ComponentSource3d {
    fn new(handle: &str, rev: &str) -> Option<Self> { Some(Self(handle.parse().ok()?, rev.parse().ok()?)) }
}
pub struct WorldSceneState {
    draws: Vec<Draw>,
    instance_interaction_ids: BTreeMap<String, String>,
    meshes: BTreeMap<String, Mesh>,
}
struct Draw { mesh_key: String, instances: Vec<Instance> }
struct Instance { id: String, component_source: Option<ComponentSource3d> }
struct Mesh;
impl Mesh {
    fn component_label(&self, _field: Mesh3dField, group: u32) -> Result<Option<u64>, ()> { Ok((group == 0).then_some(42)) }
}
${addresses.slice(start, end)}
}
${resolve}
#[test]
fn qualified_lowpoly_targets_bind_to_physical_draws() {
    let scene = WorldSceneState {
        draws: vec![Draw { mesh_key: "triangle".into(), instances: vec![
            ${fixture.instances.map(({ id }) => `Instance { id: ${literal(id)}.into(), component_source: None }`).join(", ")}
        ] }],
        instance_interaction_ids: [
            ${fixture.instances.map(({ id, interactionId }) => `(${literal(id)}.into(), ${literal(interactionId)}.into())`).join(", ")}
        ].into(),
        meshes: [("triangle".into(), Mesh)].into(),
    };
    ${testCases}
    assert_eq!(world_component_preview_target(&scene, "a.face.0", "face"), None);
    assert_eq!(world_component_preview_target(&scene, "lowpoly-document.a.face.0", "edge"), None);
    assert_eq!(world_component_preview_target(&scene, "lowpoly-document.a.face.01", "face"), None);
}
#[test]
fn source_scoped_target_requires_live_revision_and_label() {
    let scene = WorldSceneState {
        draws: vec![Draw { mesh_key: "triangle".into(), instances: vec![Instance { id: "a".into(), component_source: Some(ComponentSource3d(1, 2)) }] }],
        instance_interaction_ids: [("a".into(), "lowpoly-document.a".into())].into(),
        meshes: [("triangle".into(), Mesh)].into(),
    };
    assert_eq!(world_component_preview_target(&scene, "lowpoly-document.a.face.0~1~42~2", "face"), Some(("a", 0)));
    for target in ["lowpoly-document.a.face.0~1~42~1", "lowpoly-document.a.face.0~1~43~2", "lowpoly-document.a.face.0"] {
        assert_eq!(world_component_preview_target(&scene, target, "face"), None);
    }
}
`;

const work = join(import.meta.dir, "🗑️generated", "native-component-target-source");
mkdirSync(work, { recursive: true });
const rust = join(work, "resolver.rs");
const binary = join(work, process.platform === "win32" ? "resolver.exe" : "resolver");
await Bun.write(rust, source);
const compiled = Bun.spawnSync(["repo", "tools", "exec", "--light", "rustup", "--", "run", "stable", "rustc", "--edition=2021", "--test", rust, "-o", binary], { stdout: "inherit", stderr: "inherit" });
assert.equal(compiled.exitCode, 0);
const checked = Bun.spawnSync([binary], { stdout: "inherit", stderr: "inherit" });
assert.equal(checked.exitCode, 0);
