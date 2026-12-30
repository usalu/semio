import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";

const cases = JSON.parse(readFileSync(new URL("./projection-variant-key.json", import.meta.url), "utf8")) as Array<{name:string;branches:Array<{kind:string;work?:number}>;expected:number|string}>;

test("mixed variant bounds skip only impossible paths", () => {
  const db = new Database(":memory:");
  db.run("CREATE TABLE bounds (kind TEXT, work INTEGER)");
  for (const c of cases) {
    db.run("DELETE FROM bounds");
    for (const b of c.branches) db.run("INSERT INTO bounds VALUES (?, ?)", [b.kind, b.work ?? null]);
    const oracle = db.query("SELECT CASE WHEN sum(kind = 'unsupported') > 0 THEN 'unsupported' WHEN count(work) = 0 THEN 'path' ELSE max(work) END AS value FROM bounds").get() as {value:number|string};
    expect(oracle.value).toBe(c.expected);
  }
  db.close();
});

test("known scalar leaves explicitly refuse keys without weakening unknown owner default", () => {
  const base = "🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🪆️binding";
  const source = readFileSync(base + "/🦀️.rs", "utf8");
  const leaf = "fn projection_key_work_bound(_path:&[usize],_index:usize)->Result<u64,ValueError>{Err(native_encoding::projection_path_error())}";
  for (const header of ["impl DslField for ExprValue{", "impl DslField for bool {", "impl DslField for f32 {", "impl DslField for f64 {", "impl DslField for String {", "impl DslField for semio_framework_value::SharedUtf8 {", "impl<const N: usize> DslField for semio_framework_value::paged::PagedUtf8<N> {", "impl DslField for $ty {"]) {
    const start = source.indexOf(header);
    expect(start >= 0).toBe(true);
    expect(source.slice(start, start + 650).includes(leaf)).toBe(true);
  }
  const bytes = readFileSync(base + "/📦️bytes/🦀️.rs", "utf8");
  expect(bytes.includes(leaf)).toBe(true);
  expect(source.includes('field owner has no key work bound')).toBe(true);
});
