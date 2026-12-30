import {afterAll, expect, test} from "bun:test";
import {mkdir, mkdtemp, rm, writeFile} from "node:fs/promises";
import {join} from "node:path";
import {parse} from "@babel/parser";
import vectors from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🩺️attest/🧪️tests/🧫️fixtures/url-closure-vectors.json";
import {importClosureV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🛡️resilience/🧱️attestation-support/🟦️.ts";

const generated=join(import.meta.dir,"🗑️generated");
await mkdir(generated,{recursive:true});
const root=await mkdtemp(join(generated,"closure-"));
afterAll(async()=>{await rm(root,{recursive:true,force:true});});

for(const vector of vectors)test(vector.name,async()=>{
 const directory=join(root,vector.name.replaceAll(" ","-"));
 await mkdir(directory,{recursive:true});
 await writeFile(join(directory,"entry.mjs"),vector.source);
 await writeFile(join(directory,"asset.json"),"{}\n");
 const statement=parse(vector.source,{sourceType:"module"}).program.body[0];
 const oracle=statement.type==="ImportDeclaration"?statement.source.value:statement.type==="ExpressionStatement"&&statement.expression.type==="NewExpression"&&statement.expression.arguments[0]?.type==="StringLiteral"?statement.expression.arguments[0].value:null;
 expect(oracle).toBe(vector.asset);
 expect(await importClosureV1(directory,["entry.mjs"])).toContain(vector.asset.slice(2));
});
