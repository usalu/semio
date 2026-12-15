import { test, expect } from "bun:test";
import { readFileSync } from "node:fs";

for (const [dimension, dir] of [["2d", "◻️2d"], ["3d", "🧊️3d"]] as const) {
  for (const [mode, folder, kind] of [["editor", "✏️editor", "Editor"], ["viewer", "👁️viewer", "Viewer"]] as const) {
    test(`WFC ${dimension} ${mode} mounts the real artifact app`, () => {
      const base = `🌎️hub/🧩️compositions/🀄️wfc/🗃️apps/${dir}/${folder}`;
      const manifest = Bun.TOML.parse(readFileSync(`${base}/📦️packages/🦀️rust/Cargo.toml`, "utf8")) as any;
      const source = readFileSync(`${base}/🦀️.rs`, "utf8");
      expect(manifest.package.name).toBe(`semio-hub-wfc-wfc${dimension}-${mode}-app`);
      expect(manifest.dependencies[`semio-s-artifact-wfc-${dimension}`].workspace).toBe(true);
      expect(manifest.lib.path).toBe("../../🦀️.rs");
      expect(source).toContain(`semio_s_artifact_wfc_${dimension}::${mode}::wfc${dimension}::Wfc${dimension}⟪kind⟫`.replace("⟪kind⟫", kind));
      expect(source).toContain(`pub enum Wfc${dimension}${kind}Apps: PluginApp`);
      expect(source).toContain(`${kind}(Wfc${dimension}${kind}App)`);
    });
  }
}

for (const [dimension, dir] of [["2d", "◻️2d"], ["3d", "🧊️3d"]] as const) {
  test(`WFC ${dimension} registers its aggregate artifact in its own unit`, () => {
    const base = `🌎️hub/🧩️compositions/🀄️wfc/🗃️apps/${dir}`;
    const manifest = Bun.TOML.parse(readFileSync(`${base}/📦️packages/🦀️rust/Cargo.toml`, "utf8")) as any;
    const source = readFileSync(`${base}/🦀️.rs`, "utf8");
    expect(manifest.package.name).toBe(`semio-hub-wfc-wfc${dimension}-registration`);
    expect(manifest.dependencies["semio-hub-wfc-apps"].workspace).toBe(true);
    expect(manifest.dependencies["semio-plugin"].workspace).toBe(true);
    expect(manifest.dependencies[`semio-s-artifact-wfc-${dimension}`].workspace).toBe(true);
    expect(source).toContain("pub fn artifact() -> semio_plugin::declarations::ArtifactDeclaration<semio_hub_wfc_apps::WfcApps>");
    expect(source).toContain(`semio_s_artifact_wfc_${dimension}::artifact::<semio_hub_wfc_apps::WfcApps>()`);
    expect(source).toContain("pub fn register_mutation_rosters(");
    const editor = source.indexOf(`.editor_mutation_roster::<semio_s_artifact_wfc_${dimension}::editor::wfc${dimension}::Wfc${dimension}Editor>()`);
    const viewer = source.indexOf(`.viewer_mutation_roster::<semio_s_artifact_wfc_${dimension}::viewer::wfc${dimension}::Wfc${dimension}Viewer>()`);
    expect(editor).toBeGreaterThan(-1);
    expect(viewer).toBeGreaterThan(editor);
  });
}
