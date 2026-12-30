import assert from "node:assert/strict";
import {dirname,join,resolve,sep} from "node:path";
import {pathToFileURL} from "node:url";
import {updates} from "./ifc-diagnostic-navigation-v3-portable.ts";
const output=process.argv[2];assert.ok(output&&resolve(output).startsWith(resolve(import.meta.dirname,"🗑️generated")+sep));
const app=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/app.ts"),build=Bun.build.bind(Bun);
Bun.build=options=>build({...options,plugins:[...(options.plugins??[]),{name:"diagnostic-navigation",setup(builder){builder.onLoad({filter:/[.]ts$/},args=>{const contents=updates.get(resolve(args.path));return contents===undefined?undefined:{contents,loader:"ts",resolveDir:dirname(args.path)};});}}]});
try{await import(pathToFileURL(join(dirname(app),"build.ts")).href);}finally{Bun.build=build;}
