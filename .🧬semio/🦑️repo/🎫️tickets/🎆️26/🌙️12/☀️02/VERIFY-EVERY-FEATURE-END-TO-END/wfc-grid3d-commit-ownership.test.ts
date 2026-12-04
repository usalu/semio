import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { resolveWindowActions } from "../../../../../../../🧰️framework/🔨️modules/🎯️action-bus/🟦️.ts";

const root = "✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/";
const text = (path: string) => readFileSync(root + path, "utf8");

test("Grid3D source declares fill completion at app scope and both windows resolve it", () => {
  const editor = text("🦀️.rs");
  const grid = text("🎭️modes/✏️edit/🪟️windows/🧱️grid/🦀️.rs");
  const preview = text("🎭️modes/✏️edit/🪟️windows/👁️preview/🦀️.rs");
  const tool = text("🎭️modes/✏️edit/🛠️tools/🪣️fill/🦀️.rs");
  expect(editor).toMatch(/fn commit_fill_action\(\)[\s\S]*?bounded_catalog\("commit-fill"[\s\S]*?InteractiveJobClassification::Migrated/u);
  expect(editor).toMatch(/pub fn create_grid3d_editor\(\)[\s\S]*?\.action_with\(commit_fill_action\(\)\)/u);
  expect(editor).toMatch(/"commit-fill"\s*=>\s*Ok\(Grid3dEditorCommand::CommitFill/u);
  expect(editor).toMatch(/tool_id:\s*"commit-fill",\s*lanes:\s*&\[semio_plugin::ArtifactToolPublicationLane::Transient\]/u);
  expect(tool).toMatch(/Effect::DispatchAction\s*\{[^}]*action:\s*"commit-fill"\.into\(\)/u);
  expect(grid).not.toContain("commit-fill");
  expect(preview).not.toContain("commit-fill");
  const prior = JSON.parse(readFileSync(new URL("./🗑️generated/wfc-current-panel-wfc2d/modules/🀄️wfc/🔣️.json", import.meta.url), "utf8"));
  const app = prior.manifest.apps.find((row: any) => row.id === "s.wfc.grid3d@1/*#editor");
  expect(app).toBeDefined();
  const priorGrid = app.windowKinds.find((row: any) => row.id === "wfc-grid3d-grid");
  const priorPreview = app.windowKinds.find((row: any) => row.id === "wfc-grid3d-preview");
  const action = priorPreview.actions.find((row: any) => row.id === "commit-fill");
  expect(action).toBeDefined();
  expect(resolveWindowActions(app, priorGrid).some(row => row.id === "commit-fill")).toBe(false);
  const projected = { ...app, actions: [...app.actions, action], windowKinds: app.windowKinds.map((window: any) => ({...window, actions: window.actions.filter((row: any) => row.id !== "commit-fill")})) };
  const db = new Database(":memory:");
  try {
    db.exec("CREATE TABLE ownership(scope TEXT, id TEXT)");
    db.run("INSERT INTO ownership VALUES ('app', 'commit-fill')");
    for (const window of projected.windowKinds) {
      const expected = db.query("SELECT COUNT(*) AS n FROM ownership WHERE id = 'commit-fill' AND scope IN ('app', ?)").get(window.id) as {n: number};
      expect(resolveWindowActions(projected, window).filter(row => row.id === "commit-fill").length).toBe(expected.n);
    }
  } finally { db.close(); }
});
