import { readFileSync } from "node:fs";
import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import ts from "typescript";
import type { BrowserDocumentProgramV1 } from "../../🚪️opening/🟦️.ts";
import type { ShellDocumentHostV1, ShellDocumentTaskV1 } from "../../🪝️shell/🟦️.tsx";
import vectors from "./🧫️.json" with { type: "json" };

const path = new URL("../../🪝️shell/🟦️.tsx", import.meta.url);
const file = ts.createSourceFile(path.pathname, readFileSync(path, "utf8"), ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX);
function startProgramNode(node: ts.Node): ts.FunctionDeclaration | undefined {
  if (ts.isFunctionDeclaration(node) && node.name?.text === "startShellProgramV1") return node;
  return ts.forEachChild(node, startProgramNode);
}
const declaration = startProgramNode(file)!;
const authored = ts.transpileModule(declaration.getText(file), { compilerOptions: { target: ts.ScriptTarget.ESNext, module: ts.ModuleKind.None } }).outputText;

test.each(vectors)("Library readback $name reports exact byte progress and current custody", async (vector) => {
  const oracle = new Database(":memory:");
  oracle.run("CREATE TABLE progress(completed INTEGER, total INTEGER)");
  const controller = new AbortController();
  const reason = new Error("cancel readback");
  const task = { signal: controller.signal, progress(completed: number, total: number | null) {
    oracle.run("INSERT INTO progress VALUES (?, ?)", [completed, total]);
  } };
  const expected = Uint8Array.of(5, 6, 7, 8);
  const observed: { recorded: number[] | null } = { recorded: null };
  let encoded = 0;
  const start = new Function("parseSurfaceAppId", "browserActorV1", "encodeDocumentArchiveBytes", "noteLoadedArchiveV1", `${authored}
return startShellProgramV1;`)(
    () => ({ role: "editor" }), () => "actor",
    (value: Uint8Array) => { encoded += 1; return value; },
    (_key: string, value: Uint8Array) => { observed.recorded = [...value]; },
  ) as (host: ShellDocumentHostV1, schema: string, name: string, task: ShellDocumentTaskV1, role: "editor", started: () => void) => Promise<BrowserDocumentProgramV1>;
  const handle = {
    pluginId: "remodel",
    createApp: async () => 1,
    loadAppDocumentArchive: async () => {},
    readAppDocumentArchive: async (_id: number, signal: AbortSignal, progress?: ShellDocumentTaskV1["progress"]) => {
      expect(signal).toBe(controller.signal);
      progress?.(0, null);
      if (vector.cancel) controller.abort(reason);
      else progress?.(expected.byteLength, expected.byteLength);
      return expected;
    },
  };
  const app = { id: "edit", io: { artifactSchema: "remodel" } };
  const host = { primaryApp: () => app, programs: () => [{ app, handle }] } as unknown as ShellDocumentHostV1;
  try {
    const program = await start(host, "remodel", "Copy", task, "editor", () => {});
    if (vector.cancel) await expect(program.archive()).rejects.toBe(reason);
    else await expect(program.archive()).resolves.toEqual(expected);
    const events = oracle.query<{ completed: number; total: number | null }, []>("SELECT completed,total FROM progress ORDER BY rowid").all();
    expect(events).toEqual(vector.progress);
    expect(observed.recorded).toEqual(vector.saved);
    expect(encoded).toBe(vector.cancel ? 0 : 1);
  } finally { oracle.close(); }
});
