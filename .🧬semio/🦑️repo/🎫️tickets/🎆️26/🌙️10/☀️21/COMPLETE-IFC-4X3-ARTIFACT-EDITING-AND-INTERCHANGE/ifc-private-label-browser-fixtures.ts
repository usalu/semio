import assert from "node:assert/strict";
import { readFileSync, writeFileSync, mkdirSync } from "node:fs";
import { createHash } from "node:crypto";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
import { makeFixture } from "./ifc-earlier-private-label-fixture.ts";

const directory = resolve(import.meta.dirname, "🗑️generated");
const fixtures = join(directory, "private-label-browser");
mkdirSync(fixtures, { recursive: true });
const compare = process.argv[2] === "--compare";
const pkg = join(directory, "web-ifc-proof");
const web = createRequire(join(pkg, "package.json"))(join(pkg, "web-ifc-api-node.js"));
const api = new web.IfcAPI();
await api.Init();
const oldLine = "#9001=IFCPROPERTYSINGLEVALUE('Reference',$,IFCLABEL('Reference A'),$);";
const newLine = "#9001=IFCPROPERTYSINGLEVALUE('Reference',$,IFCLABEL('T\\X2\\00E4\\X0\\g 42'),$);";
const digest = (body: Buffer | string) => createHash("sha256").update(body).digest("hex");
try {
  for (const [index, edition] of (["IFC4", "IFC2X3"] as const).entries()) {
    for (const variant of ["private", "property-shared", "set-shared", "type-owned"]) {
      const fixture = await makeFixture(edition, variant);
      const filename = join(fixtures, edition.toLowerCase() + "-" + variant + ".ifc");
      if (!compare) {
        writeFileSync(filename, fixture, { flag: "wx" });
        console.log(JSON.stringify({ edition, variant, filename, sha256: digest(fixture) }));
        continue;
      }
      if (variant !== "private") continue;
      const path = process.argv[index + 3];
      assert.ok(path, "The exact browser export is required for " + edition);
      const original = readFileSync(filename);
      const edited = readFileSync(path);
      assert.equal(original.toString("utf8"), fixture);
      assert.equal(fixture.split(oldLine).length, 2);
      assert.ok(edited.equals(Buffer.from(fixture.replace(oldLine, newLine))), "STEP bytes changed outside the property value");
      const before = api.OpenModel(original), after = api.OpenModel(edited);
      try {
        assert.equal(api.GetModelSchema(before), edition);
        assert.equal(api.GetModelSchema(after), edition);
        assert.equal(api.GetLine(before, 9001).NominalValue.value, "Reference A");
        assert.equal(api.GetLine(after, 9001).NominalValue.value, "Täg 42");
        const rows = api.GetAllLines(before);
        const afterRows = api.GetAllLines(after);
        assert.equal(rows.size(), afterRows.size());
        for (let offset = 0; offset < rows.size(); offset++) {
          const id = rows.get(offset), left = api.GetRawLineData(before, id), right = api.GetRawLineData(after, id);
          assert.equal(afterRows.get(offset), id);
          if (id === 9001) {
            assert.equal(right.arguments[2].typecode, web.IFCLABEL);
            left.arguments[2] = right.arguments[2];
          }
          assert.deepEqual(right, left);
        }
        console.log(JSON.stringify({ edition, records: rows.size(), path, sha256: digest(edited) }));
      } finally {
        api.CloseModel(before);
        api.CloseModel(after);
      }
    }
  }
} finally {
  api.Dispose();
}
