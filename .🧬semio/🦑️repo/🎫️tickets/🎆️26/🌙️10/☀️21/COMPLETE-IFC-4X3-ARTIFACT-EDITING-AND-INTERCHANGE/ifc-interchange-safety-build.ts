import assert from "node:assert/strict";
import {join,resolve,sep} from "node:path";
import {pathToFileURL} from "node:url";
import {readFileSync} from "node:fs";
const mode = process.argv[3];
assert.ok(mode === undefined || mode === "--with-navigation" || mode === "--r165" || mode === "--r166" || mode === "--r167" || mode === "--r168" || mode === "--r169" || mode === "--r170" || mode === "--r171" || mode === "--r172" || mode === "--r173" || mode === "--r174" || mode === "--r175" || mode === "--r176" || mode === "--r177" || mode === "--r178" || mode === "--r179" || mode === "--r180" || mode === "--r181" || mode === "--r182" || mode === "--r183" || mode === "--r184" || mode === "--r185" || mode === "--r186" || mode === "--r187" || mode === "--r188" || mode === "--r189" || mode === "--r207" || mode === "--r206" || mode === "--r205" || mode === "--r204" || mode === "--r200" || mode === "--r199" || mode === "--r197" || mode === "--r195" || mode === "--r194" || mode === "--r193" || mode === "--r190");
const {prototype,updates} = mode === "--r207" ? await import("./ifc-standalone-r207-portable.ts") : mode === "--r206" ? await import("./ifc-standalone-r206-portable.ts") : mode === "--r205" ? await import("./ifc-standalone-r205-portable.ts") : mode === "--r204" ? await import("./ifc-standalone-r204-portable.ts") : mode === "--r200" ? await import("./ifc-standalone-r200-portable.ts") : mode === "--r199" ? await import("./ifc-standalone-r199-portable.ts") : mode === "--r197" ? await import("./ifc-standalone-r197-portable.ts") : mode === "--r195" ? await import("./ifc-standalone-r195-portable.ts") : mode === "--r194" ? await import("./ifc-standalone-r194-portable.ts") : mode === "--r193" ? await import("./ifc-standalone-r193-portable.ts") : mode === "--r190" ? await import("./ifc-standalone-r190-portable.ts") : mode === "--r189" ? await import("./ifc-standalone-r189-portable.ts") : mode === "--r188" ? await import("./ifc-standalone-r188-portable.ts") : mode === "--r187" ? await import("./ifc-standalone-r187-portable.ts") : mode === "--r186" ? await import("./ifc-standalone-r186-portable.ts") : mode === "--r185" ? await import("./ifc-standalone-r185-portable.ts") : mode === "--r184" ? await import("./ifc-standalone-r184-portable.ts") : mode === "--r183" ? await import("./ifc-standalone-r183-portable.ts") : mode === "--r182" ? await import("./ifc-standalone-r182-portable.ts") : mode === "--r181" ? await import("./ifc-standalone-r181-portable.ts") : mode === "--r180" ? await import("./ifc-standalone-r180-portable.ts") : mode === "--r179" ? await import("./ifc-standalone-r179-portable.ts") : mode === "--r178" ? await import("./ifc-standalone-r178-portable.ts") : mode === "--r177" ? await import("./ifc-standalone-r177-portable.ts") : mode === "--r176" ? await import("./ifc-standalone-r176-portable.ts") : mode === "--r175" ? await import("./ifc-standalone-r175-portable.ts") : mode === "--r174" ? await import("./ifc-standalone-r174-portable.ts") : mode === "--r173" ? await import("./ifc-standalone-r173-portable.ts") : mode === "--r172" ? await import("./ifc-standalone-r172-portable.ts") : mode === "--r171" ? await import("./ifc-standalone-r171-portable.ts") : mode === "--r170" ? await import("./ifc-standalone-r170-portable.ts") : mode === "--r169" ? await import("./ifc-standalone-r169-portable.ts") : mode === "--r168" ? await import("./ifc-standalone-r168-portable.ts") : mode === "--r167" ? await import("./ifc-standalone-r167-portable.ts") : mode === "--r166" ? await import("./ifc-standalone-r166-portable.ts") : mode === "--r165" ? await import("./ifc-standalone-r165-portable.ts") : mode === "--with-navigation" ? await import("./ifc-standalone-r164-portable.ts") : await import("./ifc-interchange-safety-portable.ts");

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
