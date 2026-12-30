import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import ts from "typescript";
import { parseArgs } from "node:util";
import { isAbsolute, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import fixture from "./forms-browser-describe-route.json";
import { browserDescribeArgumentsV1 } from "./../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️browser-describe/🟦️.ts";

test("coordinator selects the official scoped release browser descriptor owner", () => {
 const path = new URL("./current-forms-release.ts", import.meta.url);
 const source = ts.createSourceFile(path.pathname,readFileSync(path,"utf8"),ts.ScriptTarget.Latest,true,ts.ScriptKind.TS);
 const found: ts.CallExpression[] = [];
 const visit = (n:ts.Node):void => { if(ts.isCallExpression(n) && ts.isIdentifier(n.expression) && n.expression.text === "step" && ts.isStringLiteral(n.arguments[0]) && n.arguments[0].text === fixture.label) found.push(n); ts.forEachChild(n,visit); };
 visit(source); expect(found).toHaveLength(1);
 const args = found[0]!.arguments[1]!; expect(ts.isArrayLiteralExpression(args)).toBe(true);
 if (!ts.isArrayLiteralExpression(args)) throw Error("literal command required");
 expect(args.elements.slice(0,4).map(e=>ts.isStringLiteral(e)?e.text:null)).toEqual(fixture.command);
 expect(args.elements[4]?.getText(source)).toBe('...(snapshotRoot ? ["--snapshot-root", snapshotRoot] : [])');
 expect(found[0]!.arguments[2]?.getText(source)).toBe("{ SEMIO_BUILD_MODE: \"release\" }");
 expect(found[0]!.getText(source)).not.toContain("published-emitter");
 expect(browserDescribeArgumentsV1(["forms"])).toEqual(fixture.expanded);
 expect(() => browserDescribeArgumentsV1([])).toThrow();
 const text = source.getFullText();
 expect(text).toContain("await step(\"Forms static React preview\", launch(distribution, \"build-preview\"");
 const full: ts.CallExpression[] = [];
 const findFull = (n:ts.Node):void => { if(ts.isCallExpression(n) && ts.isIdentifier(n.expression) && n.expression.text === "step" && ts.isStringLiteral(n.arguments[0]) && n.arguments[0].text === "Forms static React build") full.push(n); ts.forEachChild(n,findFull); };
 findFull(source); expect(full).toHaveLength(1);
 const command=full[0]!.arguments[1]!; expect(ts.isArrayLiteralExpression(command)).toBe(true);
 if(!ts.isArrayLiteralExpression(command))throw Error("literal full command required");
 expect(command.elements.map(e=>ts.isStringLiteral(e)?e.text:null)).toEqual(fixture.fullCommand);
 const environment=full[0]!.arguments[2]!.getText(source);
 for(const field of ['SEMIO_BUILD_MODE: "release"','SEMIO_PLUGIN_CATALOG: undefined','SEMIO_STATIC_SITE: "1"','S_HUB_URL: ""','S_DATA_DIR: ""','SEMIO_SITE_ENGINES: "editor,graph"']) expect(environment).toContain(field);
 const branch=full[0]!.parent.parent; expect(branch.getText(source)).not.toContain('"Forms registry session"');
 expect(text).toContain("await waitForGraphReceiptV1(workspace, graphOwner, cancel.signal)");
 expect(text).toContain("SEMIO_LANGUAGE: \"en\"");
});

test("only the scoped preview accepts a retained absolute source cut", () => {
 const path = new URL("./current-forms-release.ts", import.meta.url);
 const source = ts.createSourceFile(path.pathname,readFileSync(path,"utf8"),ts.ScriptTarget.Latest,true,ts.ScriptKind.TS);
 const fn = source.statements.find(n=>ts.isFunctionDeclaration(n) && n.name?.text === "parseFormsBuildOptionsV1");
 if (!fn) throw Error("Forms option owner required");
 const code = ts.transpileModule(fn.getText(source).replace(/^export /u, "") + ";return parseFormsBuildOptionsV1;", {compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const parse = new Function("parseArgs", "isAbsolute", code)(parseArgs, isAbsolute);
 const id = "20261227T012345678Z-123-abc", graph = "20261227T012345678Z-124-def", lock = "20261227T012345678Z-125-ghi", absolute = resolve("cut");
 for (const row of fixture.snapshotCases) {
  const options = row.options.map(value => value === "GRAPH" ? graph : value === "LOCK" ? lock : value === "ABS" ? absolute : value);
  const invoke = () => parse([id, id.replace("123", "126"), id.replace("123", "127"), ...options]);
  if (row.refuse) expect(invoke).toThrow();
  else expect(invoke()).toMatchObject({preview:true,snapshotRoot:absolute,lockOwner:lock});
 }
 expect(browserDescribeArgumentsV1(["forms", "--snapshot-root", absolute]).slice(-2)).toEqual(["--snapshot-root", absolute]);
});

test("publication refuses a source-cut option before reading a receipt", async () => {
 const child = Bun.spawn([process.execPath, fileURLToPath(new URL("./current-forms-release.ts", import.meta.url)), "--publish-after", "20261227T012345678Z-123-abc", "native.txt", "--snapshot-root", resolve("cut")], {stdout:"pipe",stderr:"pipe"});
 const [code,error] = await Promise.all([child.exited,new Response(child.stderr).text()]);
 expect(code).not.toBe(0); expect(error).toContain("Provide the completed Forms build run id");
});
