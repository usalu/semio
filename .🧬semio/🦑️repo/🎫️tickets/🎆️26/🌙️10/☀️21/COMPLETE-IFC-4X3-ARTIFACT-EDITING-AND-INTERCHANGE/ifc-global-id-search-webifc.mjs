import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
const require = createRequire(import.meta.url), web = require("./🗑️generated/web-ifc-proof/web-ifc-api-node.js");
const vector = JSON.parse(await readFile(new URL("./ifc-global-id-search.json", import.meta.url), "utf8"));
const api = new web.IfcAPI();
await api.Init();
try {
  for (const edition of vector.editions) {
    const rows = vector.rows.map(row => "#" + row.id + "=" + row.type + "('" + row.guid + "',$,'" + row.name + "',$,$);").join("\n");
    const source = "ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION(('ViewDefinition [CoordinationView]'),'2;1');\nFILE_NAME('search.ifc','2026-01-01T00:00:00',(''),(''),'','','');\nFILE_SCHEMA(('" + edition + "'));\nENDSEC;\nDATA;\n" + rows + "\n#2000=IFCPERSON('0BBBBBBBBBBBBBBBBBBBBB',$,$,$,$,$,$,$);\nENDSEC;\nEND-ISO-10303-21;\n";
    const model = api.OpenModel(new TextEncoder().encode(source));
    try {
      for (const row of vector.rows) {
        const line = api.GetLine(model, row.id);
        assert.equal(line.GlobalId.value, row.guid);
        assert.equal(line.Name.value, row.name);
      }
      assert.equal(api.GetLine(model, 2000).GlobalId, undefined);
      console.log(JSON.stringify({ edition, identities: vector.rows.map(row => [row.id, api.GetLine(model, row.id).GlobalId.value]) }));
    } finally { api.CloseModel(model); }
  }
} finally { api.Dispose(); }
