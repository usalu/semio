import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { existsSync, readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const mirror = fileURLToPath(new URL("../📦️packages/🦀️rust/🪞️mirror/🦀️.rs", import.meta.url));
const schema = fileURLToPath(new URL("../../🔣️.json", import.meta.url));

test("declared solver and symmetry mutations have one owner with leaf, diff and inverse", () => {
  const source = readFileSync(mirror, "utf8"), db = new Database(":memory:");
  try {
    const declared = db.query("SELECT json_extract(value, '$.required[0]') AS name FROM json_each(?, '$.oneOf') WHERE json_extract(value, '$.required[0]') IN ('ChangeSolver','ChangeTileSymmetry') ORDER BY name").all(readFileSync(schema, "utf8"));
    expect(declared).toEqual([{name:"ChangeSolver"},{name:"ChangeTileSymmetry"}]);
    for (const [module, directory, typename] of [["change_solver","🎛️change-solver","ChangeSolver"],["change_tile_symmetry","🪞️change-tile-symmetry","ChangeTileSymmetry"]]) {
      const start = source.indexOf("pub mod " + module + " {");
      expect(start).toBeGreaterThanOrEqual(0);
      const body = source.slice(start, source.indexOf("\n                        }", start));
      for (const [suffix, declaration] of [["","mod component;"],["/🔺️diff","pub mod diff;"],["/↩️inverse","pub mod inverse;"]]) {
        expect(body).toContain('#[path = "../../../../' + directory + suffix + '/🦀️.rs"]');
        expect(body).toContain(declaration);
        expect(existsSync(resolve(dirname(mirror), "../../../../" + directory + suffix + "/🦀️.rs"))).toBe(true);
      }
      expect(readFileSync(resolve(dirname(mirror), "../../../../" + directory + "/🦀️.rs"), "utf8")).toContain("pub struct " + typename);
      const prefix = "semio_s_artifact_wfc_grid2d_create_tile::standards::v1::subsets::any::schema::mutations::" + module;
      for (const relativePath of [
        "✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/📦️packages/🦀️rust/🪞️mirror/🦀️.rs",
        "✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📦️packages/🦀️rust/🪞️mirror/🦀️.rs",
        "✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🦀️.rs",
      ]) {
        const downstream = readFileSync(resolve(relativePath), "utf8");
        expect(downstream).toContain(prefix + "::*");
        expect(downstream.includes(prefix + "::{diff, inverse}") || (downstream.includes(prefix + "::diff;") && downstream.includes(prefix + "::inverse;"))).toBe(true);
      }
    }
  } finally { db.close(); }
});
