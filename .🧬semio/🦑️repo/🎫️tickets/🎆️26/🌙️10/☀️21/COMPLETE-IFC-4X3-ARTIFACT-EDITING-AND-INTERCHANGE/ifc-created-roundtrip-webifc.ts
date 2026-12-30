/** 🔬 Reads real exported files with the already pinned independent WebIFC oracle. */
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { join } from "node:path";
import { requireCreatedWallReadbackV1, type CreatedWallExpectedV1 } from "./ifc-created-roundtrip-oracle";

const [firstPath, reopenedPath, expectedPath] = process.argv.slice(2);
if (!firstPath || !reopenedPath || !expectedPath || process.argv.length !== 5) throw Error("Expected first export, reopened export and identity JSON");
const expected = JSON.parse(await readFile(expectedPath, "utf8")) as CreatedWallExpectedV1;
const root = join(import.meta.dirname, "🗑️generated", "web-ifc-proof");
const manifest = JSON.parse(await readFile(join(root, "package.json"), "utf8"));
if (manifest.version !== "0.0.81") throw Error("Unexpected WebIFC oracle version");
const web = createRequire(join(root, "package.json"))(join(root, "web-ifc-api-node.js"));
const api = new web.IfcAPI();
await api.Init();
try {
  const rows = [];
  for (const path of [firstPath, reopenedPath]) {
    const bytes = new Uint8Array(await readFile(path));
    const model = api.OpenModel(bytes);
    try {
      const ids = api.GetAllLines(model);
      let matches = 0, selected: any = null;
      for (let i = 0; i < ids.size(); i++) {
        const id = ids.get(i), line = api.GetLine(model, id);
        if (line?.GlobalId?.value === expected.globalId) { matches++; selected = line; }
      }
      rows.push({ schema: api.GetModelSchema(model), expressId: selected?.expressID ?? 0, globalId: selected?.GlobalId?.value ?? "", type: selected?.type === web.IFCWALL ? "IFCWALL" : "OTHER", matches, sha256: createHash("sha256").update(bytes).digest("hex") });
    } finally { api.CloseModel(model); }
  }
  requireCreatedWallReadbackV1(expected, rows[0]!, rows[1]!);
  console.log(JSON.stringify({ parser: "WebIFC 0.0.81", scope: "parsed-wall-identity-only", files: rows }));
} finally { api.Dispose(); }
