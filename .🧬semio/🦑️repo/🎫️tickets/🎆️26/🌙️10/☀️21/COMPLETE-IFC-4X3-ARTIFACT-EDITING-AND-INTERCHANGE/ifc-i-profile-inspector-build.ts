import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {dirname,join,resolve,sep} from "node:path";
import {pathToFileURL} from "node:url";
import {iProfileInspectorUpdates} from "./ifc-i-profile-inspector-overlay.ts";
const updates=iProfileInspectorUpdates(),root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype"),build=join(root,"build.ts"),app=join(root,"app.ts"),output=process.argv[2];assert.ok(output&&resolve(output).startsWith(resolve(import.meta.dirname,"🗑️generated")+sep));
const original=Bun.build.bind(Bun);Bun.build=options=>original({...options,plugins:[...(options.plugins??[]),{name:"material-ticket",setup(builder){builder.onResolve({filter:/[.]ts$/u},args=>{const target=resolve(args.resolveDir,args.path);if(updates.has(target))return{path:target}});builder.onLoad({filter:/[.]ts$/u},args=>{const contents=updates.get(resolve(args.path));if(contents!==undefined)return{contents,loader:"ts",resolveDir:dirname(args.path)}})}}]});
const source=readFileSync(build,"utf8"),anchor='  readFile(join(root, "app.ts"), "utf8"),';assert.equal(source.split(anchor).length,2);const content=updates.has(app)?source.replace(anchor,()=>`  Promise.resolve(${JSON.stringify(updates.get(app)!)}),`):source;Bun.plugin({name:"material-build",setup(builder){builder.onLoad({filter:/build[.]ts$/u},args=>args.path===build?{contents:content,loader:"ts",resolveDir:root}:undefined)}});try{await import(pathToFileURL(build).href)}finally{Bun.build=original}
