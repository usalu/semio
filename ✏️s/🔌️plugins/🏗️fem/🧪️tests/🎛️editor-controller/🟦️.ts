import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "../🧫️fixtures/🎛️editor-controllers.json" with { type: "json" };

const workspace = new URL("../../../../../", import.meta.url);
const fem = new URL("../../", import.meta.url);
const descriptor = new URL("🌎️hub/🧩️compositions/🏗️fem/🧩️component/🔣️.json", workspace);

test("panel actions address the mounted FEM editor in each dimension", async () => {
  const { manifest } = await Bun.file(descriptor).json();
  using db = new Database(":memory:");
  const address = db.query("SELECT 's.fem.fem' || ? || '@1/*#editor' AS controller");
  for (const row of fixture) {
    const source = new URL(`🗿️artifacts/${row.artifactDirectory}/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/`, fem);
    const [terminology, editor] = await Promise.all([
      Bun.file(new URL("🗣️terminology/🦀️.rs", source)).text(),
      Bun.file(new URL(`${row.editor}/🦀️.rs`, source)).text(),
    ]);
    const dimension = row.dimension.toUpperCase();
    expect(address.get(row.dimension)).toEqual({ controller: row.controller });
    expect(manifest.apps.find((app: { id: string }) => app.id === row.controller)?.controllerId).toBe(row.controller);
    expect(terminology).toContain(`pub const FEM${dimension}_APP_ID: &str = "${row.controller}";`);
    expect(terminology).toContain(`ActionFactory::new(FEM${dimension}_PLAY_CONTROLLER_ID)`);
    expect(editor).toContain(`controller: FEM${dimension}_PLAY_CONTROLLER_ID,`);
  }
});
