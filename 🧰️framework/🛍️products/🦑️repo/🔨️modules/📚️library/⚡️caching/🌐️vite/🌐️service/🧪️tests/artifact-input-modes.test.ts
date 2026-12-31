/** 🗂️ Stays in the normal Vite configuration path when retaining unprojected artifacts. */
import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import ts from "typescript";
import cases from "./artifact-input-modes.json" with { type: "json" };

const source = readFileSync(new URL("../../🟦️.ts", import.meta.url), "utf8");
const tree = ts.createSourceFile("vite.ts", source, ts.ScriptTarget.Latest, true);
const service = tree.statements.find(node => ts.isFunctionDeclaration(node) && node.name?.text === "serveVite");
if (!service) throw Error("Missing Vite service entry");
const executable = ts.transpileModule(service.getText(tree).replace(/^export /u, "") + "\nreturn serveVite;", {
  compilerOptions: { target: ts.ScriptTarget.ES2022 },
}).outputText;

for (const row of cases) test(row.name, async () => {
  const control = { signal: new AbortController().signal };
  const recheck = async () => {};
  const atCapacity = Error("capacity input observed");
  const observed: boolean[] = [];
  type Control = typeof control;
  const ports = {
    requireIssuedResourceControlInvocationV1: () => {},
    createRequestedIssuedResourceControlV1: () => control,
    readBuildMode: (value: string) => value,
    requireViteBuildIntentV1: () => process.cwd(),
    withRepositoryCacheStoreV1: (_workspace: string, _store: string, _invocation: unknown, _phase: unknown, body: (store: unknown, control: Control) => unknown) => body({}, control),
    withViteStorageV1: (_workspace: string, _mode: string, _owner: string, _invocation: unknown, _phase: unknown, body: (store: unknown, layout: unknown, temporary: string, control: Control) => unknown) => body({}, {}, ".", control),
    withViteArtifactInputsV1: (_inputs: unknown, body: (control: Control, check: typeof recheck) => unknown) => body(control, recheck),
    captureViteArtifactInputsV1: async () => ({ recheck }),
    readViteServiceCompilerCapacityV1: (_policy: string | undefined, captured: boolean) => {
      observed.push(captured);
      throw atCapacity;
    },
  };
  const serveVite = new Function(...Object.keys(ports), executable)(...Object.values(ports));
  await expect(serveVite({ invocation: {}, control, port: 0, mode: "release", ...(row.projected ? { projectArtifactConfig: async () => ({}) } : {}) })).rejects.toBe(atCapacity);
  expect(observed).toEqual([row.captured]);
});

test("SQLite independently classifies the two declared input modes", () => {
  const db = new Database(":memory:");
  try {
    const rows = db.query<{ captured: 0 | 1 }, [string]>("SELECT CASE WHEN json_extract(value, '$.projected') THEN 1 ELSE 0 END AS captured FROM json_each(?)").all(JSON.stringify(cases));
    expect(rows.map(row => Boolean(row.captured))).toEqual(cases.map(row => row.captured));
  } finally {
    db.close();
  }
});
