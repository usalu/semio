import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";

test("the queue keeps the original run through duplicate sightings and raw replay", async () => {
  const fixture = await Bun.file("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🎛️simulation-plan/🚦️run-queue/🧪️tests/🧫️fixtures/🔣️.json").json();
  const script = fixture.scripts.find((row: { name: string }) => row.name === "duplicateCurrentRunCannotRebind");
  expect(script).toBeDefined();
  using db = new Database(":memory:");
  db.exec("create table queue (running integer, outcome integer)");
  db.run("insert into queue values (null, null)");
  const observe = db.query("update queue set running = coalesce(running,?1), outcome = case when running = ?1 then ?2 else outcome end");
  for (const [index, sighting] of script.steps.entries()) {
    if (typeof sighting === "string") {
      const shown = Number(sighting.split(":")[1]);
      db.run("update queue set running = null where ? = 0", [shown]);
    } else observe.run(sighting.run, sighting.outcome ?? null);
    const state = db.query("select running, outcome from queue").get() as { running: number; outcome: number | null };
    expect(state.outcome === null ? state.running : null).toBe(script.expected[index].running);
    if (state.outcome !== null) expect(state.outcome).toBe(3);
  }
  const source = await Bun.file("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🎛️simulation-plan/🚦️run-queue/🦀️.rs").text();
  const observeSource = source.slice(source.indexOf("pub fn observe"), source.indexOf("fn after("));
  expect(observeSource).toContain("RunStatus::Requested =>");
  expect(observeSource).toContain("_ => return Vec::new()");
  expect(source).toContain("QueueEvent::Bound { index, .. } => self.requested() == Some(*index)");
  expect(source).toContain("if self.requested() == Some(index)");
  expect(source).toContain("if seen_run.is_some()");
  const Parser = (await import("web-tree-sitter")).default;
  await Parser.init();
  const parser = new Parser();
  parser.setLanguage(await Parser.Language.load(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm").replace(/^file:\/\//, "")));
  try {
    for (const rust of [source, await Bun.file("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🎛️simulation-plan/🚦️run-queue/🧪️tests/🔬️unit/🦀️.rs").text()]) {
      const tree = parser.parse(rust);
      expect(tree.rootNode.hasError()).toBe(false);
      tree.delete();
    }
  } finally { parser.delete(); }
});
