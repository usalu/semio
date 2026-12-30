import {afterAll,expect,test} from "bun:test";
import {mkdir,mkdtemp,rm,writeFile} from "node:fs/promises";
import {join} from "node:path";
import {parse} from "@babel/parser";
import vectors from "./closure-negative-vectors.json";
import {importClosureV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🛡️resilience/🧱️attestation-support/🟦️.ts";

const generated=join(import.meta.dir,"🗑️generated");
await mkdir(generated,{recursive:true});
const root=await mkdtemp(join(generated,"closure-negative-"));
afterAll(async()=>{await rm(root,{recursive:true,force:true});});

for(const vector of vectors)test(vector.name,async()=>{
 const directory=join(root,vector.name.replaceAll(" ","-"));
 await mkdir(directory,{recursive:true});
 await writeFile(join(directory,"entry.mjs"),vector.source);
 await writeFile(join(directory,"asset.json"),"{}\n");
 const tree=parse(vector.source,{sourceType:"module"});
 const hasUrl=(node:unknown):boolean=>{if(Array.isArray(node))return node.some(hasUrl);if(node===null||typeof node!=="object")return false;const value=node as Record<string,any>;return value.type==="NewExpression"&&value.callee?.type==="Identifier"&&value.callee.name==="URL"&&value.arguments?.[0]?.type==="StringLiteral"&&value.arguments[0].value===vector.asset||Object.values(value).some(hasUrl);};
 const actual=hasUrl(tree.program);
 expect(actual).toBe(vector.expected);
 expect((await importClosureV1(directory,["entry.mjs"])).includes(vector.asset.slice(2))).toBe(vector.expected);
});
