import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import ts from "typescript";
import { captureNxAuthorizerSourcesV1 } from "../../../⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts";

test("component target receives the original invocation through its focused owner", () => {
  const root = resolve(import.meta.dir, "../../../../../../../..");
  const law = JSON.parse(readFileSync(resolve(import.meta.dir, "🧫️components-entry.json"), "utf8"));
  const project = JSON.parse(readFileSync(resolve(root, "📋️project.json"), "utf8"));
  const target = project.targets[law.command];
  expect(target.options.forwardAllArgs).toBe(law.forwardAllArgs);
  expect(target.cache).toBe(law.cache);
  expect(target.metadata.semio.cache.class).toBe("side-effecting");
  const args = target.options.command.split(" ");
  expect(args[0]).toBe("repo");
  expect(args[2]).toBe(law.command);
  const path = resolve(root, args[1]);
  const source = ts.createSourceFile(path, readFileSync(path, "utf8"), ts.ScriptTarget.Latest, true, ts.ScriptKind.TS);
  const imports: string[] = [];
  const visit = (node: ts.Node): void => {
    if (ts.isCallExpression(node) && node.expression.kind === ts.SyntaxKind.ImportKeyword && node.arguments[0] && ts.isStringLiteral(node.arguments[0])) imports.push(node.arguments[0].text);
    ts.forEachChild(node, visit);
  };
  visit(source);
  expect(imports).toEqual([]);
  expect(source.text).toContain('from "./🟦️.ts"');
  expect(source.text).toContain(law.implementation);
  expect(source.text).toContain("receiveScriptProcessInvocation");
  expect(source.text).toContain("invocation: original");
  expect(source.text).toContain("register(\"components\", ComponentsScript)");
  expect(source.text).not.toContain("dependencyGateV1");
});

test("component describe forwards separate support and module publishers",()=>{
 const law=JSON.parse(readFileSync(resolve(import.meta.dir,"🧫️components-entry.json"),"utf8")),path=resolve(import.meta.dir,"../🟦️.ts"),source=ts.createSourceFile(path,readFileSync(path,"utf8"),ts.ScriptTarget.Latest,true,ts.ScriptKind.TS);let found=false;
 const visit=(node:ts.Node):void=>{if(ts.isCallExpression(node)&&ts.isIdentifier(node.expression)&&node.expression.text==="describeComponentsV1"){found=node.arguments.length===7&&node.arguments[5]?.getText(source)===law.supportCallback&&node.arguments[6]?.getText(source)==="onModulePublished"}ts.forEachChild(node,visit)};visit(source);expect(found).toBe(true);
});

test("component entry captures its driver without the unrelated cut entry", async () => {
  const root = resolve(import.meta.dir, "../../../../../../../..");
  const target = JSON.parse(readFileSync(resolve(root, "📋️project.json"), "utf8")).targets.components;
  const entry = target.options.command.split(" ")[1].replace(/^\.\//, "");
  const snapshot = await captureNxAuthorizerSourcesV1(root, entry, AbortSignal.timeout(120_000));
  const files = snapshot.manifest.sources.map(source => source.path);
  expect(files.some(path => path.endsWith("🔌️plugin/📦️packages/🦀️rust/🏗️build/🧩️driver-stages/🟦️.ts"))).toBe(true);
  expect(files.some(path => path.endsWith("🛠️dev/📸️cut/🚪️entry/🟦️.ts"))).toBe(false);
}, 120_000);


