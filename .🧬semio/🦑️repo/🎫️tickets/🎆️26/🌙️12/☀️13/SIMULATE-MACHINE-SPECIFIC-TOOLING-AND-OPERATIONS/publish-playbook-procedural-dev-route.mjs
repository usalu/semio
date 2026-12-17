import assert from "node:assert/strict";
import { readFile,writeFile } from "node:fs/promises";
const pkg="✏️s/🔌️plugins/📖️playbook/🧩️extensions/🌀️procedural/🧩️component/📦️packages/🦀️rust/Cargo.toml";
const test="✏️s/🧑‍💻dev/🧩️catalog/📣️publication/🧪️tests/🟦️.ts";
const before=await readFile(pkg,"utf8"), old=await readFile(test,"utf8");
const anchor='contributes = ["playbook.blockKind", "forms.questionKind"]';
assert.equal(before.split(anchor).length,2,pkg);
const route=`${anchor}

[[package.metadata.semio.playground]]
variant = "playbook-procedural"
app = "s.playbook.procedural@1/*#editor"
compositionConfigPath = "✏️s/🧑‍💻dev/🧩️catalog/🧊️wgpu/🟦️.ts"
ports = { react = 6011, wgpu = 6111 }`;
const render=' const rows=renderCatalogFiles(workspace,undefined,"exclude",publication).playgrounds,definitions:{id:string;path:string}[]=[];';
assert.equal(old.split(render).length,2,test);
const coverage=`
 const prefix="on-artifact-kind:";
 for(const entry of entries){
  const kinds=(entry.activationEvents??[]).filter(event=>event.startsWith(prefix+"s.")).map(event=>event.slice(prefix.length));
  const landing=kinds.length===1&&rows.some(row=>row.pluginId===entry.pluginId&&!row.app);
  for(const kind of kinds)expect(landing||rows.some(row=>row.app?.startsWith(kind+"@")),entry.pluginId+" "+kind).toBe(true);
 }
 const procedural=rows.find(row=>row.variant==="playbook-procedural");
 expect(procedural?.pluginId).toBe("playbook-module-procedural");
 expect(procedural?.app).toBe("s.playbook.procedural@1/*#editor");
`;
let next=old.replace(render,render.replace("rows=renderCatalogFiles(workspace,undefined,\"exclude\",publication).playgrounds,definitions","{playgrounds:rows,entries}=renderCatalogFiles(workspace,undefined,\"exclude\",publication),definitions"));
const end=' for(const definition of definitions)expect(definition.id==="s.stdio.idf"?!!idf:rows.some(row=>row.app?.startsWith(definition.id+"@")),definition.path+" "+definition.id).toBe(true);';
assert.equal(next.split(end).length,2,test);next=next.replace(end,end+coverage);
for(const [file,original,after] of [[pkg,before,before.replace(anchor,route)],[test,old,next]]){
 assert.equal(await readFile(file,"utf8"),original,file);
 await writeFile(file,after);
}
console.log("Added the procedural playbook editor route and covered activation-declared artifacts");
