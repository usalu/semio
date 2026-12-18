import { test, expect } from "bun:test";
import { readFileSync } from "node:fs";
import { EventEmitter } from "node:events";
import { PassThrough } from "node:stream";
import { createInterface } from "node:readline";
import { Database } from "bun:sqlite";
import ts from "typescript";
const CARGO_BUILD_OWNER_PID_ENV = "CARGO_BUILD_OWNER_PID";
const fixture = JSON.parse(readFileSync(new URL("./🧫️fixtures/progress.json", import.meta.url), "utf8"));
const source = readFileSync(new URL("../../../📦️binary/🟦️.ts", import.meta.url), "utf8");
const ast = ts.createSourceFile("mcp.ts", source, ts.ScriptTarget.Latest, true);
const names = ["mcpStagingEnvironment", "runMcpRepoChildV1"];
const declarations = ast.statements.filter(node => ts.isFunctionDeclaration(node) ? names.includes(node.name?.text ?? "") : ts.isVariableStatement(node) && node.declarationList.declarations.some(declaration => ts.isIdentifier(declaration.name) && names.includes(declaration.name.text)));
const code = ts.transpileModule(declarations.map(node => node.getText(ast).replace(/^export /u, "")).join("\n"), { compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.None } }).outputText;


test("child diagnostics are bounded before newline and preserve split UTF-8 and delimiters", async () => {
  const child = Object.assign(new EventEmitter(), {stdout: new PassThrough(), stderr: new PassThrough()});
  const run = new Function("startToolV1", "createInterface", "process", "CARGO_BUILD_OWNER_PID_ENV", code + ";return runMcpRepoChildV1;")(() => child, createInterface, {env: {}, pid: 99}, CARGO_BUILD_OWNER_PID_ENV);
  const progress: string[] = [], settled = run("root", [], (line: string) => progress.push(line));
  const db = new Database(":memory:");
  try {
    const oracle = db.query("select substr(?1,1,?2) || '… [truncated]' value");
    const oversized = oracle.get("x".repeat(fixture.oversizedBytes), fixture.limit) as {value:string};
    const scalarPrefix = "x".repeat(fixture.limit - 1);
    const scalarAtLimit = oracle.get(scalarPrefix, fixture.limit) as {value:string};
    child.stdout.write("x".repeat(fixture.oversizedBytes));
    expect(progress).toEqual([]);
    child.stdout.write("\r");
    child.stdout.write(Buffer.from([10, 0xc3]));
    child.stdout.write(Buffer.from([0xa9, 10]));
    child.stdout.write(`${fixture.bomText}\n${scalarPrefix}${fixture.limitScalar}\n`);
    child.stderr.end("last");
    child.stdout.end();
    child.emit("close", 0);
    expect(await settled).toBe(0);
    expect(progress).toEqual([oversized.value, fixture.short, fixture.bomText, scalarAtLimit.value, fixture.final]);
  } finally { db.close(); }
});
