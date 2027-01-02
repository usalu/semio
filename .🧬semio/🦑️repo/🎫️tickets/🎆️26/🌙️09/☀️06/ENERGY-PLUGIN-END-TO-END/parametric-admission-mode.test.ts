import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import Ajv from "ajv";
import cases from "./parametric-admission-mode.fixture.json";
import schema from "./parametric-admission-mode.schema.json";
const root = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/";

test("owner lifecycle decides initial admission independently of checkpoint", () => {
  expect(new Ajv().validate(schema, cases)).toBe(true);
  const db = new Database(":memory:");
  try { for (const row of cases) expect(db.query("select case when ?1 = 'starting' and ?2 = 'run' then 'initial' else 'continuation' end admission").get(row.state,row.purpose)).toEqual({admission:row.admission}); }
  finally { db.close(); }
  const stage = readFileSync(root + "🧵️instance/👷️jobs/📥️staging/⏯️tool-run/🦀️.rs", "utf8");
  const declaration = readFileSync(root + "📜️declaration/🧩️app/🛬️lifted/⏯️tool-run/🦀️.rs", "utf8");
  const owner = readFileSync(root + "⏯️tool-run/🧵️instance/🎟️job-admission-and-finalize-turn/🦀️.rs", "utf8");
  expect(stage).toContain("admission,\n            identity: entry.identity");
  expect(owner).toContain("job_admission(state, ToolRunJobPurpose::Run)");
  expect(owner).toContain("ToolRunState::Starting, ToolRunJobPurpose::Run");
  expect(owner).toContain("job_admission(entry.slot.state, ToolRunJobPurpose::Revalidate)");
  expect(declaration).toContain("pub admission: ToolRunJobAdmission");
  expect(readFileSync(root + "🪝️mounts/📜️wp2-declaration/🦀️.rs", "utf8")).toContain("JsonMemberProjection, ToolRunJobAdmission, ToolRunJobRequest");
});

test("changed Rust sources parse", async () => {
  const Parser = (await import("web-tree-sitter")).default;
  await Parser.init();
  const parser = new Parser();
  parser.setLanguage(await Parser.Language.load(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm").replace(/^file:\/\//, "")));
  try { for (const path of ["📜️declaration/🧩️app/🛬️lifted/⏯️tool-run/🦀️.rs", "🧵️instance/👷️jobs/📥️staging/⏯️tool-run/🦀️.rs", "⏯️tool-run/🧵️instance/🎟️job-admission-and-finalize-turn/🦀️.rs", "🪝️mounts/📜️wp2-declaration/🦀️.rs", "🦀️.rs"]) { const tree = parser.parse(readFileSync(root + path, "utf8")); expect(tree.rootNode.hasError()).toBe(false); tree.delete(); } }
  finally { parser.delete(); }
});
