import assert from "node:assert/strict";
import {join,resolve,sep} from "node:path";
import {pathToFileURL} from "node:url";
import {readFileSync} from "node:fs";
const mode = process.argv[3];
assert.ok(mode === undefined || mode === "--with-navigation" || mode === "--r165" || mode === "--r166" || mode === "--r167" || mode === "--r168" || mode === "--r169" || mode === "--r170");
const {prototype,updates} = mode === "--r170" ? await import("./ifc-standalone-r170-portable.ts") : mode === "--r169" ? await import("./ifc-standalone-r169-portable.ts") : mode === "--r168" ? await import("./ifc-standalone-r168-portable.ts") : mode === "--r167" ? await import("./ifc-standalone-r167-portable.ts") : mode === "--r166" ? await import("./ifc-standalone-r166-portable.ts") : mode === "--r165" ? await import("./ifc-standalone-r165-portable.ts") : mode === "--with-navigation" ? await import("./ifc-standalone-r164-portable.ts") : await import("./ifc-interchange-safety-portable.ts");

const output = process.argv[2];
assert.ok(output && resolve(output).startsWith(resolve(import.meta.dirname,"🗑️generated")+sep));
const build = Bun.build.bind(Bun);
Bun.build = options => build({...options,plugins:[...(options.plugins??[]),{name:"ifc-interchange-safety",setup(builder){
  builder.onLoad({filter:/[.]ts$/},args=>{
    const contents=updates.get(resolve(args.path));
    return contents===undefined?undefined:{contents,loader:"ts"};
  });
}}]});
const html=updates.get(join(prototype,"index.html"));
const buildPath=join(prototype,"build.ts");
if(html!==undefined){
  const app=updates.get(join(prototype,"app.ts"));
  assert.ok(app!==undefined);
  const original=readFileSync(buildPath,"utf8");
  const anchor='  readFile(join(root, "index.html"), "utf8"),\n  readFile(join(root, "app.ts"), "utf8"),';
  assert.equal(original.split(anchor).length,2);
  const source=original.replace(anchor,`  Promise.resolve(${JSON.stringify(html)}),\n  Promise.resolve(${JSON.stringify(app)}),`);
  Bun.plugin({name:"authenticated-standalone-markup",setup(builder){
    builder.onLoad({filter:/build[.]ts$/},({path})=>path===buildPath?{contents:source,loader:"ts",resolveDir:prototype}:undefined);
  }});
}
try { await import(pathToFileURL(buildPath).href); } finally { Bun.build=build; }
