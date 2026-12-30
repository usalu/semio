import assert from "node:assert/strict";
import {join,resolve,sep} from "node:path";
import {pathToFileURL} from "node:url";
import {readFileSync} from "node:fs";
import {axislessUnsetUpdates} from "./ifc-unset-app-overlay.ts";
const prototype=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
const updates=axislessUnsetUpdates(),output=process.argv[2];
assert.ok(output && resolve(output).startsWith(resolve(import.meta.dirname,"🗑️generated")+sep));
const build=Bun.build.bind(Bun);
Bun.build=options=>build({...options,plugins:[...(options.plugins??[]),{name:"ifc-unset",setup(builder){builder.onLoad({filter:/[.]ts$/},args=>{const contents=updates.get(resolve(args.path));return contents===undefined?undefined:{contents,loader:"ts"};});}}]});
const html=updates.get(join(prototype,"index.html")),app=updates.get(join(prototype,"app.ts")),buildPath=join(prototype,"build.ts");
assert.ok(html&&app);
const original=readFileSync(buildPath,"utf8"),anchor='  readFile(join(root, "index.html"), "utf8"),\n  readFile(join(root, "app.ts"), "utf8"),';
assert.equal(original.split(anchor).length,2);
const source=original.replace(anchor,`  Promise.resolve(${JSON.stringify(html)}),\n  Promise.resolve(${JSON.stringify(app)}),`);
Bun.plugin({name:"unset-markup",setup(builder){builder.onLoad({filter:/build[.]ts$/},({path})=>path===buildPath?{contents:source,loader:"ts",resolveDir:prototype}:undefined);}});
try{await import(pathToFileURL(buildPath).href)}finally{Bun.build=build}
