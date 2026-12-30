import assert from "node:assert/strict";
import {dirname,join,resolve,sep} from "node:path";
import {pathToFileURL} from "node:url";
import {updates} from "./ifc-earlier-property-edit-compose.ts";
import {virtual} from "./ifc-earlier-property-mutation-compose.ts";
import {path as app} from "./ifc-earlier-property-edit-app-shadow.ts";
const output=process.argv[2];assert.ok(output&&resolve(output).startsWith(resolve(import.meta.dirname,"🗑️generated")+sep));
const build=Bun.build.bind(Bun);
Bun.build=options=>build({...options,plugins:[...(options.plugins??[]),{name:"property-edit-shadow",setup(builder){
 builder.onResolve({filter:/(?:private_label|earlier_property_query|earlier-property-gate|earlier-property-panel)[.]ts$/},args=>{if(!args.importer||!args.path.startsWith("."))return;const file=resolve(dirname(args.importer),args.path);if(virtual.has(file))return {path:file,namespace:"property-virtual"};});
 builder.onLoad({filter:/.*/,namespace:"property-virtual"},args=>({contents:updates.get(args.path)!,loader:"ts",resolveDir:dirname(args.path)}));
 builder.onLoad({filter:/[.]ts$/},args=>{const contents=updates.get(resolve(args.path));return contents===undefined?undefined:{contents,loader:"ts",resolveDir:dirname(args.path)};});
}}]});
try{await import(pathToFileURL(join(dirname(app),"build.ts")).href);}finally{Bun.build=build;}
