import assert from "node:assert/strict";
import {join,resolve,sep} from "node:path";
import {pathToFileURL} from "node:url";
import {updates} from "./ifc-shell-surface-overlay.ts";
const prototype=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype"),output=process.argv[2];assert.ok(output&&resolve(output).startsWith(resolve(import.meta.dirname,"🗑️generated")+sep));
const map=updates(),build=Bun.build.bind(Bun);Bun.build=options=>build({...options,plugins:[...(options.plugins??[]),{name:"shell-surface",setup(b){b.onLoad({filter:/[.]ts$/},({path})=>{const contents=map.get(resolve(path));return contents===undefined?undefined:{contents,loader:"ts"}})}}]});
try{await import(pathToFileURL(join(prototype,"build.ts")).href)}finally{Bun.build=build}
