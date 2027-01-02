import { expect, test } from "bun:test";
import Ajv from "ajv";
import { Database } from "bun:sqlite";
import { build } from "./declared-media-transport-stage";

test("the pinned transport projects declared fields and accounts for ownership", async () => {
  const files = build();
  expect(files[0].after).toContain("physical.is_none_or(|n| n > Self::MAXIMUM_BYTES)");
  expect(files[1].after).toContain("refusal.params().iter().try_fold(refusal.code().len()");
  expect(files[3].after).toContain("refusal.params().get(index).map");
  expect(files[4].after).toContain("refusal.into_parts()");
  expect(files[5].after).toContain("wallet.copy_encode_text_into(native, value, &mut state.parameters.1, 2)?");
  expect(files[5].after).toContain("state.entries.push((std::mem::take");
  const ownership = files.find(file => file.path.includes("app-owned-media-error"))!.after;
  const sweep = ownership.split("fn declared_media_fault_callback_cancellation", 2)[1]!;
  expect(sweep).toContain("for cut in 1..=256u64");
  expect(sweep).toContain("MediaError::declared(");
  expect(sweep).toContain("refusal.params()[1].1.as_ptr()");
  expect(sweep).toContain("assert!(completed");
  const Parser = (await import("web-tree-sitter")).default;
  await Parser.init();
  const parser = new Parser();
  parser.setLanguage(await Parser.Language.load(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm").replace(/^file:\/\//, "")));
  try { for (const file of files) { const tree = parser.parse(file.after); expect(tree.rootNode.hasError()).toBe(false); tree.delete(); } }
  finally { parser.delete(); }
});

test("the neutral bound cases agree with SQLite's byte and uniqueness oracle", async () => {
  const rows = await Bun.file(import.meta.dir + "/declared-media-transport.json").json();
  const schema = await Bun.file(import.meta.dir + "/declared-media-transport.schema.json").json();
  expect(new Ajv().validate(schema, rows)).toBe(true);
  const db = new Database(":memory:");
  try {
    const check = db.query(`select length(cast(?1 as blob)) + coalesce((select sum(length(cast(json_extract(value, '$[0]') as blob)) + length(cast(json_extract(value, '$[1]') as blob))) from json_each(?2)), 0) <= 4096 and ?3 <= 16384 and json_array_length(?2) <= 16 and (select count(*) = count(distinct json_extract(value, '$[0]')) from json_each(?2)) as bounded`);
    const validCode = /^[a-z][a-z0-9]*(?:-[a-z0-9]+)*(?:\.[a-z][a-z0-9]*(?:-[a-z0-9]+)*){2,}$/u;
    for (const row of rows) {
      const { bounded } = check.get(row.code, JSON.stringify(row.params), row.capacity) as { bounded: number };
      expect(Boolean(bounded) && validCode.test(row.code)).toBe(row.accepted);
    }
  } finally { db.close(); }
});
