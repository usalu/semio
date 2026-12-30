const fs = require("node:fs");
const path = require("node:path");
const fixture = process.argv[2];
const original = fs.readFileSync(fixture, "utf8");
const before = 'const catalog = cases.map(row=>row.value).concat(ownerCases.map(row=>({...row.offered.report,source:row.offered.source})))';
if (!original.includes(before)) throw Error("Source fixture catalog changed");
const after = [
'const rows = JSON.parse(fs.readFileSync(path.join(__dirname, "compare-report-row-action-fixtures.json"), "utf8"));',
'const owner = ownerCases[0].offered.source;',
'const token = rows[0].token;',
'const actionToken = text.match(/    pub fn action_token\\([\\s\\S]+?\\n    \\}/)[0];',
'const arm = viewWork.match(/                ViewIntent::GoToChange\\(_\\) => \\{\\n([\\s\\S]+?)\\n                \\}/)[1].replace("return forwarded(Vec::new());", "return false;");',
'const rowGuard = "struct HeldReport { comparison: String }\\nfn row_is_current(current: &HeldReport, index_source: Option<DocumentIndexSource<\' _>>, value: &Value) -> bool {\\n" + arm + "\\ntrue\\n}";'.replace("<' _>", "<'_>"),
'const db = new (require("node:sqlite").DatabaseSync)(":memory:");',
'const expectedRow = db.prepare("SELECT coalesce(? = ? COLLATE BINARY, 0) AS ok");',
'for (const row of rows) assert.equal(Boolean(expectedRow.get(row.token, row.other).ok), row.accepted, row.name);',
'const liveRow = "Some(DocumentIndexSource{instance:" + owner.instance + ",document:" + rsString(owner.document) + ",revision:[" + owner.revision + "]})";',
'const rowChecks = rows.map((row, i) => "let current=HeldReport{comparison:" + JSON.stringify(String(i + cases.length + ownerCases.length)) + ".into()}; assert_eq!(row_is_current(&current," + liveRow + ",&" + value({extra:row.other}) + ")," + row.accepted + "," + rsString(row.name) + ");").join("\\n");',
'const catalog = cases.map(row=>row.value).concat(ownerCases.map(row=>({...row.offered.report,source:{...row.offered.source,actionToken:token}})), rows.map(row=>({changes:[],omitted:0,active:null,source:{...owner,actionToken:row.token}})))',
].join("\n");
const updated = original.replace(before, after)
  .replace("document: String, revision: [u8; 32] }',", "document: String, revision: [u8; 32], action_token: String }',")
  .replace("decoder, ownerMethod, '}',", "decoder, ownerMethod, actionToken, '}',")
  .replace("reader,\n'fn main()", "reader, rowGuard,\n'fn main()")
  .replace("checks, ownerChecks, ", "checks, ownerChecks, rowChecks, ");
fs.writeFileSync(fixture, updated);
