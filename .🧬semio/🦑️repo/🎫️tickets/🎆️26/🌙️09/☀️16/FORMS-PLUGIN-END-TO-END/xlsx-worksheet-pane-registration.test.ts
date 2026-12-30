import { expect, test } from "bun:test";
import { resolve } from "node:path";

const mutationRoot = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧬️mutations";
const read = (file: string) => Bun.file(resolve(mutationRoot, file)).text();
const kind = "set-worksheet-pane";

test("the worksheet pane mutation is exposed by each XLSX wire surface", async () => {
  const [rust, text, typescript, graphql, protobuf, schemaText, oracleText] = await Promise.all([
    read("🦀️.rs"),
    read("../../🚪️io/📝️text/🧬️mutations/🦀️.rs"),
    read("🟦️.ts"),
    read("🔗️.graphql"),
    read("🛰️.proto"),
    read("🔣️.json"),
    read("../../🔮️oracles/🔣️.json"),
  ]);

  const references = (JSON.parse(schemaText).oneOf as { $ref: string }[]).map(entry => entry.$ref);
  expect(references.filter(ref => ref.endsWith("/" + kind + "/schema.json"))).toHaveLength(1);
  const declared = JSON.parse(oracleText) as { suites?: { kinds?: string[] }[] };
  const manifestKinds = Object.values(declared).flatMap(rows => Array.isArray(rows) ? rows.flatMap(row => row?.kinds ? [row.kinds] : []) : []);
  expect(manifestKinds.find(kinds => kinds.includes("set-numeric-cells"))?.slice(5, 8)).toEqual([
    "set-numeric-cells", kind, "insert-cell",
  ]);
  expect(rust).toContain('SetWorksheetPane(set_worksheet_pane::SetWorksheetPane)');
  expect(rust).toContain('SetWorksheetPane(operation) => ConflictPath::worksheet');
  expect(text).toContain('XlsxMutation::SetWorksheetPane(set_worksheet_pane::SetWorksheetPane');
  expect(text).toContain('"set-worksheet-pane" =>');
  expect(typescript).toContain("mutation: 'setWorksheetPane'");
  expect(graphql).toContain('SET_WORKSHEET_PANE');
  expect(protobuf).toContain('SetWorksheetPane set_worksheet_pane = 27;');
});
