import {test, expect} from "bun:test";
import law from "./host-timer-repeat.json";
import schema from "./host-timer-repeat.schema.json";
import Ajv from "ajv";
import {Database} from "bun:sqlite";

test("executor recurrence follows the schema and independent SQL oracle", async () => {
  expect(new Ajv({strict:false}).validate(schema, law)).toBe(true);
  const db = new Database(":memory:");
  for (const row of law) {
    const expiry = BigInt(row.expiry), now = BigInt(row.now), period = BigInt(row.period);
    const next = now + period - (now - expiry) % period;
    expect(next <= (1n << 64n) - 1n ? next.toString() : null).toBe(row.next);
    if (now < 10000000000000n) {
      const sql = db.query("select ?2 + ?3 - ((?2 - ?1) % ?3) as value").get(Number(expiry), Number(now), Number(period)) as {value:number};
      expect(BigInt(sql.value).toString()).toBe(row.next);
    }
  }
  db.close();
  const source = await Bun.file("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/⚡️effects/🎛️async-effect-executor/🦀️.rs").text();
  const native = await Bun.file("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/⚡️effects/🧪️tests/🔬️unit/🦀️.rs").text();
  expect(source.includes("next_timer_deadline(next_ms, runtime.now_ms().await, step)")).toBe(true);
  expect(source.includes("next_ms.saturating_add(step)")).toBe(false);
  expect(source.includes("now_ms.checked_add(after_ms)")).toBe(true);
  expect(native.includes("timer_executor_skips_backlog_and_releases_at_clock_end")).toBe(true);
  const Parser = (await import("web-tree-sitter")).default;
  await Parser.init();
  const parser = new Parser();
  parser.setLanguage(await Parser.Language.load(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm").replace(/^file:\/\//, "")));
  try { for (const text of [source, native]) { const tree = parser.parse(text); expect(tree.rootNode.hasError()).toBe(false); tree.delete(); } } finally { parser.delete(); }
});
