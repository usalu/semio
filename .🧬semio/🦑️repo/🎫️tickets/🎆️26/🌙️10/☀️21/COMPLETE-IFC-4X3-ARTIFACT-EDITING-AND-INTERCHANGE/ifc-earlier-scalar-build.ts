import assert from "node:assert/strict";
import {dirname,join,resolve,sep} from "node:path";
import {pathToFileURL} from "node:url";
import {updates,virtual} from "./ifc-earlier-scalar-compose.ts";
import {path as app} from "./ifc-earlier-scalar-app-shadow.ts";
const output=process.argv[2];assert.ok(output&&resolve(output).startsWith(resolve(import.meta.dirname,"🗑️generated")+sep));
const build=Bun.build.bind(Bun);
Bun.build=options=>build({...options,plugins:[...(options.plugins??[]),{name:"earlier-scalar-shadow",setup(builder){
 builder.onResolve({filter:/earlier-property-scalar-ui[.]ts$/},args=>{if(!args.importer||!args.path.startsWith("."))return;const file=resolve(dirname(args.importer),args.path);if(virtual.has(file))return {path:file,namespace:"scalar-virtual"};});
 builder.onLoad({filter:/.*/,namespace:"scalar-virtual"},args=>({contents:updates.get(args.path)!,loader:"ts",resolveDir:dirname(args.path)}));
 builder.onLoad({filter:/[.]ts$/},args=>{const contents=updates.get(resolve(args.path));return contents===undefined?undefined:{contents,loader:"ts",resolveDir:dirname(args.path)};});
}}]});
try{await import(pathToFileURL(join(dirname(app),"build.ts")).href);}finally{Bun.build=build;}
