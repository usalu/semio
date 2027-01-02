// 🧪 Independently replay the neutral mesh cases with Ajv and Node byte APIs.
import Ajv from "ajv";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";

const cases = JSON.parse(readFileSync(new URL("./native-worker-mesh-cases.json", import.meta.url), "utf8"));
const validate = new Ajv().compile({
  type: "object",
  required: ["path"],
  properties: {
    path: { type: "string" },
    error: { type: "string" },
    base64: { type: "string" },
    bytes: { type: "integer", minimum: 0 },
    sha256: { type: "string" },
  },
  anyOf: [{ required: ["error"] }, { required: ["base64", "bytes", "sha256"] }],
});

function compare(rows, rest) {
  const seen = new Map();
  for (const row of rows) {
    if (!validate(row) || row.path !== "sample" || seen.has(row.path)) throw Error("invalid row");
    seen.set(row.path, row);
  }
  if (new Set(rest).size !== rest.length || rest.some((path) => path !== "sample" || seen.has(path))) throw Error("invalid rest");
  const row = seen.get("sample");
  if (!row || row.error !== undefined) return ["sample"];
  const bytes = Buffer.from(row.base64, "base64");
  if (bytes.toString("base64") !== row.base64 || bytes.length !== row.bytes ||
      createHash("sha256").update(bytes).digest("hex") !== row.sha256 ||
      !bytes.equals(Buffer.from("abc"))) return ["sample"];
  return [];
}

for (const vector of cases) {
  let actual, failed = false;
  try { actual = compare(vector.rows, vector.rest); } catch { failed = true; }
  if (failed !== Boolean(vector.error) || (!failed && JSON.stringify(actual) !== JSON.stringify(vector.different))) {
    throw Error(vector.name);
  }
}
console.log(`${cases.length} mesh wire vectors passed with Ajv and Node`);
