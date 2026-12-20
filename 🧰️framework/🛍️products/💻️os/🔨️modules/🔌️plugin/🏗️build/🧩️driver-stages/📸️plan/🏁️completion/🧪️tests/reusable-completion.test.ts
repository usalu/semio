import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { Database } from "bun:sqlite";
import ts from "typescript";
import rows from "./reusable-completion.json" with { type: "json" };

type Body = (group: unknown, recheck: () => Promise<void>) => Promise<void>;

test("reusable completion only treats an absent receipt as a cache miss", async () => {
  const name = "withReusablePreparedBrowserCompletionV1";
  const source = readFileSync(new URL("../👓️reading/🟦️.ts", import.meta.url), "utf8");
  const tree = ts.createSourceFile("reader.ts", source, ts.ScriptTarget.Latest, true);
  const declaration = tree.statements.find(node => ts.isFunctionDeclaration(node) && node.name?.text === name);
  if (!declaration) throw new Error("Missing prepared completion reader");

  const code = ts.transpileModule(declaration.getText(tree).replace(/^export /u, ""), {
    compilerOptions: { target: ts.ScriptTarget.ES2022 },
  }).outputText;
  const load = new Function(
    "requirePreparedComponentCutV1", "builtPluginModulesRootIn", "lstat", "join", "withBrowserCompletionsV1",
    code + ";return " + name,
  );
  using db = new Database(":memory:");
  const oracle = db.query<{ result: string }, [string]>(
    "select case ? when 'success' then 'reused' when 'missing' then 'miss' else 'error' end result",
  );

  for (const row of rows) {
    const missing = Object.assign(new Error("missing"), { code: "ENOENT" });
    const errors = new Map([
      ["reader-missing", missing],
      ["mismatch", new Error("Prepared browser completion emitter differs")],
      ["invalid", new Error("invalid completion")],
    ]);
    const lstat = async () => { if (row.kind === "missing") throw missing; };
    const reader = async (_workspace: unknown, _invocation: unknown, _control: unknown, _source: unknown, _rows: unknown, body: Body) => {
      const error = errors.get(row.kind);
      if (error) throw error;
      await body({}, async () => {});
    };
    const reuse = load(() => ({ sourceDigest: "held-cut" }), () => "/modules", lstat, (...parts: string[]) => parts.join("/"), reader);
    let result = "error";
    let caught: unknown;
    try {
      const reused = await reuse("/", {}, {}, {}, { directoryName: "gis" }, {}, async () => {
        if (row.kind === "callback-missing") throw missing;
      });
      result = reused ? "reused" : "miss";
    } catch (error) {
      caught = error;
    }
    expect(caught).toBe(row.kind === "callback-missing" ? missing : errors.get(row.kind));
    expect(result).toBe(row.result);
    expect(result).toBe(oracle.get(row.kind)?.result);
  }
});
