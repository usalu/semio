/** 🧰 Build a ticket-only virtual selected-type editor package. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { dirname,join,resolve,sep } from "node:path";
import { pathToFileURL } from "node:url";
import { typeLabelIntegrationUpdates } from "./ifc4-type-label-integration.ts";
const updates=typeLabelIntegrationUpdates(),root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype"),build=join(root,"build.ts"),app=join(root,"app.ts"),output=process.argv[2];
assert.ok(output&&resolve(output).startsWith(resolve(import.meta.dirname,"🗑️generated")+sep));
const original=Bun.build.bind(Bun);Bun.build=options=>original({...options,plugins:[...(options.plugins??[]),{name:"type-label-ticket",setup(builder){builder.onResolve({filter:/[.]ts$/u},args=>{const target=resolve(args.resolveDir,args.path);if(updates.has(target))return {path:target}});builder.onLoad({filter:/[.]ts$/u},args=>{const contents=updates.get(resolve(args.path));if(contents!==undefined)return {contents,loader:"ts",resolveDir:dirname(args.path)}})}}]});
const buildSource=readFileSync(build,"utf8"),anchor='  readFile(join(root, "app.ts"), "utf8"),';assert.equal(buildSource.split(anchor).length,2);
const content=buildSource.replace(anchor,()=>`  Promise.resolve(${JSON.stringify(updates.get(app)!)}),`);
Bun.plugin({name:"type-label-build",setup(builder){builder.onLoad({filter:/build[.]ts$/u},args=>args.path===build?{contents:content,loader:"ts",resolveDir:root}:undefined)}});
try{await import(pathToFileURL(build).href)}finally{Bun.build=original}
