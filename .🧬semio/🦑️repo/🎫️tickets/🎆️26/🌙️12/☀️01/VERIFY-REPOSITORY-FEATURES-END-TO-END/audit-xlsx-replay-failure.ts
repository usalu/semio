import { strict as assert } from "node:assert";
import { basename, dirname, join } from "node:path";

const source = await Bun.file(join(import.meta.dir, "xlsx-strict-journey.ts")).text();
const lines = source.split("\n");
const body = lines
  .filter(line => !line.startsWith("import ") && !line.startsWith("const { session } = await import"))
  .join("\n")
  .replaceAll("import.meta.dir", "ticket");
const javascript = new Bun.Transpiler({ loader: "ts" }).transformSync(body);
const AsyncFunction = Object.getPrototypeOf(async () => {}).constructor;
const journey = new AsyncFunction("assert", "basename", "dirname", "join", "ticket", "session", "process", "console", javascript);
const injected = new Error("primary browser failure");
const results = [];
for (const name of ["strict-array-create", "strict-array-fallback"]) {
  const out = join(import.meta.dir, "🗑️generated", "x-failure-check");
  const output = join(out, `${name}-saved.xlsx`);
  const shots: string[] = [];
  let closed = false;
  const session = async (_locale: string, _serve: string, directory: string) => ({
    page: { on() {} },
    boot: async () => { throw injected; },
    notices: async () => { throw new Error("page already closed"); },
    faults: [],
    shot: async (name: string) => { shots.push(join(directory, `${name}.png`)); },
    browser: { close: async () => {
      closed = true;
      if (name.endsWith("fallback")) throw new Error("browser already closed");
    } },
  });
  const env = {
    XLSX_REPLAY_OUTPUT: output,
    XLSX_REPLAY_CORE_SHA256: "a".repeat(64),
    XLSX_REPLAY_BRIDGE_SHA256: "b".repeat(64),
    XLSX_REPLAY_COMPONENT_JS_SHA256: "c".repeat(64),
  };
  await assert.rejects(journey(assert, basename, dirname, join, import.meta.dir, session, { cwd: process.cwd, env }, { log() {} }), error => error === injected);
  assert.deepEqual(shots, [join(out, `${name}-saved-boot-1-failure.png`)]);
  assert.equal(closed, true);
  results.push(basename(shots[0]));
}
console.log(results.join("\n"));
