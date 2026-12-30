import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import ts from "typescript";
const file = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🌐️vite/🟦️.ts";
const tree = ts.createSourceFile(file, readFileSync(file, "utf8"), ts.ScriptTarget.Latest, true);
const node = tree.statements.find((row): row is ts.FunctionDeclaration => ts.isFunctionDeclaration(row) && row.name?.text === "withAdditionalViteInputsV1");
if (!node) throw Error("Vite input continuation is missing");
const js = ts.transpileModule(node.getText(tree) + "; return withAdditionalViteInputsV1;", { compilerOptions: { target: ts.ScriptTarget.ES2022 } }).outputText;
const requireRefinement = (parent: object, child: { parent?: object }) => { if (child.parent !== parent) throw Error("wrong control"); };
const run = new Function("requireIssuedResourceControlRefinementV1", js)(requireRefinement) as (scope: unknown, control: object, body: (control: object, recheck: () => Promise<void>) => Promise<string>) => Promise<string>;
const expected = "/fixture/products/site";
test("returns the actual output with or without a borrowed input task", async () => {
 const root = {}, child = { parent: root }, checked: string[] = [];
 expect(await run(undefined, root, async (control, recheck) => { expect(control).toBe(root); await recheck(); return expected; })).toBe(expected);
 const scope = async (control: object, body: (child: object, recheck: () => Promise<void>) => Promise<void>) => { expect(control).toBe(root); await body(child, async () => { checked.push("rechecked"); }); checked.push("released"); };
 expect(await run(scope, root, async (control, recheck) => { expect(control).toBe(child); await recheck(); return expected; })).toBe(expected);
 expect(checked).toEqual(["rechecked","released"]);
});
test("rejects absent, duplicate or unissued borrowed work", async () => {
 const root = {}, child = { parent: root }, body = async () => expected;
 await expect(run(async () => {}, root, body)).rejects.toThrow("not accepted");
 await expect(run(async (_control: object, accept: (child: object, recheck: () => Promise<void>) => Promise<void>) => { await accept(child, async () => {}); await accept(child, async () => {}); }, root, body)).rejects.toThrow("already accepted");
 await expect(run(async (_control: object, accept: (child: object, recheck: () => Promise<void>) => Promise<void>) => { await accept({}, async () => {}); }, root, body)).rejects.toThrow("wrong control");
});
