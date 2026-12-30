import assert from "node:assert/strict";
import {dirname,join,resolve,sep} from "node:path";
import {pathToFileURL} from "node:url";
import {updates} from "./ifc-revolve-portable.ts";
const output=process.argv[2];assert.ok(output&&resolve(output).startsWith(resolve(import.meta.dirname,"🗑️generated")+sep));
const app=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/app.ts"),virtual=Array.from(updates.keys()).find(x=>x.endsWith("/geometry/revolve.ts"))!,build=Bun.build.bind(Bun);
Bun.build=options=>build({...options,plugins:[...(options.plugins??[]),{name:"revolve-shadow",setup(builder){builder.onResolve({filter:/revolve[.]ts$/},args=>args.importer&&args.path.startsWith(".")&&resolve(dirname(args.importer),args.path)===virtual?{path:virtual,namespace:"revolve-virtual"}:undefined);builder.onLoad({filter:/.*/,namespace:"revolve-virtual"},()=>({contents:updates.get(virtual)!,loader:"ts",resolveDir:dirname(virtual)}));builder.onLoad({filter:/[.]ts$/},args=>{const contents=updates.get(resolve(args.path));return contents===undefined?undefined:{contents,loader:"ts",resolveDir:dirname(args.path)};});}}]});
try{await import(pathToFileURL(join(dirname(app),"build.ts")).href);}finally{Bun.build=build;}
