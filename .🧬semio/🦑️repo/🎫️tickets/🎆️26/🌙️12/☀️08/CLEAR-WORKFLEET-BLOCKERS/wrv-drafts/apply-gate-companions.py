"""WRV: the boot program carries the relative imports of the gate (gate companions). Idempotent."""
import os
E="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🥾️entry/"
J=E+"🟨️.mjs";T=E+"🧪️tests/🟦️.ts"
def edit(p,old,new,marker=None,count=1):
    s=open(p,encoding="utf-8").read()
    if (marker or new) in s: return
    assert s.count(old)==count,(p,old[:70],s.count(old))
    open(p,"w",encoding="utf-8").write(s.replace(old,new))
# tests first
edit(T,'import {basename,dirname,extname,join} from "node:path";','import {basename,dirname,extname,join} from "node:path";','import {basename,dirname,extname,join} from "node:path";')
s=open(T,encoding="utf-8").read()
if "gateCompanionsV1" not in s:
    s=s.replace('import {bootChannelPolicyV1,','import {gateCompanionsV1,bootChannelPolicyV1,',1)
    s=s.replace('writeFileSync(join(bundled,"🟨️.mjs"),readFileSync(join(meshReal,"🟨️.mjs")));','writeFileSync(join(bundled,"🟨️.mjs"),readFileSync(join(meshReal,"🟨️.mjs")));copyGateCompanions(meshReal,bundled);')
    s=s.replace('writeFileSync(join(bundled,"🟨️.mjs"),program);','writeFileSync(join(bundled,"🟨️.mjs"),program);copyGateCompanions(meshReal,bundled);')
    helper='''const copyGateCompanions=(from:string,to:string):void=>{for(const path of gateCompanionsV1(readFileSync(join(from,"🟨️.mjs"),"utf8"))){mkdirSync(dirname(join(to,path)),{recursive:true});writeFileSync(join(to,path),readFileSync(join(from,path)));}};

test("the gate companions are the relative program imports of the gate: no schema, every one exists beside the gate, and the refresh installs them and the restore puts them back",()=>{
 const meshReal=join(sourceDirectory,"..","🧷️sidecars","🕸️mesh"),program=readFileSync(join(meshReal,"🟨️.mjs"),"utf8"),companions=gateCompanionsV1(program);
 expect(companions.length).toBeGreaterThan(0);
 for(const path of companions){expect(path.endsWith(".json")).toBe(false);expect(existsSync(join(meshReal,path)),path).toBe(true);}
 expect(gateCompanionsV1('import {a} from "./x/y.mjs";\\nimport s from "./s.json" with {type:"json"};\\nimport {b} from "node:fs";\\nimport {c} from "./x/y.mjs";')).toEqual(["x/y.mjs"]);
 const from=temp("gate-comp-from"),entry=temp("gate-comp-entry"),mesh=temp("gate-comp-mesh"),environment=cleanEnvironment({SEMIO_FLEET_MESH_DIR:mesh,SEMIO_FLEET_ENTRY_DIR:entry}),bundled=join(from,"mesh-source");
 mkdirSync(join(bundled,"🧬️schema"),{recursive:true});writeFileSync(join(bundled,"🧬️schema","🔣️.json"),readFileSync(join(meshReal,"🧬️schema","🔣️.json")));writeFileSync(join(bundled,"🟨️.mjs"),program);
 writeFileSync(join(mesh,"mesh.mjs"),"// old\\n");writeFileSync(join(mesh,"mesh-schema.json"),"{}\\n");
 expect(refreshGateV1({from,environment,entry}).action,"a source without its companions is refused").toBe("no-source");
 copyGateCompanions(meshReal,bundled);
 expect(refreshGateV1({from,environment,entry}).action).toBe("refreshed");
 for(const path of companions){expect(readFileSync(join(mesh,path),"utf8")).toBe(readFileSync(join(meshReal,path),"utf8"));expect(existsSync(join(entry,"gate",path)),path).toBe(true);}
 rmSync(join(mesh,companions[0]!));
 expect(restoreGateV1({entry,environment}).action).toBe("restored");
 expect(existsSync(join(mesh,companions[0]!))).toBe(true);
});

'''
    a='test("a gate source that travels beside the staged boot program'
    assert s.count(a)==1
    s=s.replace(a,helper+a)
    open(T,"w",encoding="utf-8").write(s)
# code
edit(J,'/** 🔒️ Keeps the sealed source of the gate beside the boot program','''/** 🧩️ The files the gate program imports by a relative path besides its schema (`🛡️detach/🟨️.mjs`), relative to the mesh directory with `/` separators: the installed gate runs by plain node from its own directory, so these travel with it and are installed, sealed and restored with it.
 * @see ../🧷️sidecars/🕸️mesh/🟨️.mjs */
export const gateCompanionsV1=program=>[...new Set([...program.matchAll(/^import [^\\n]*? from "\\.\\/([^"\\n]+)"/gmu)].map(match=>match[1]).filter(path=>!path.endsWith(".json")))];
const readCompanionsV1=(source,program)=>gateCompanionsV1(program).map(path=>({path,text:readFileSync(join(source,...path.split("/")),"utf8")}));
const companionsHeldV1=(directory,rows)=>rows.every(row=>{try{return readFileSync(join(directory,...row.path.split("/")),"utf8")===row.text;}catch{return false;}});
const putCompanionsV1=(directory,rows)=>{for(const row of rows){const file=join(directory,...row.path.split("/"));mkdirSync(dirname(file),{recursive:true});writeAtomic(file,row.text);}};

/** 🔒️ Keeps the sealed source of the gate beside the boot program''','const readCompanionsV1=')
edit(J,'  mkdirSync(join(target,"🧬️schema"),{recursive:true});\n  writeAtomic(join(target,"🟨️.mjs"),program);','  const companions=readCompanionsV1(source,program);\n  mkdirSync(join(target,"🧬️schema"),{recursive:true});putCompanionsV1(target,companions);\n  writeAtomic(join(target,"🟨️.mjs"),program);','const companions=readCompanionsV1(source,program);\n  mkdirSync(join(target')
# restore
edit(J,' try{program=readFileSync(join(source,"🟨️.mjs"),"utf8");schema=readFileSync(join(source,"🧬️schema","🔣️.json"),"utf8");}catch{return {action:"no-source"};}\n const verified=',' let companions;\n try{program=readFileSync(join(source,"🟨️.mjs"),"utf8");schema=readFileSync(join(source,"🧬️schema","🔣️.json"),"utf8");companions=readCompanionsV1(source,program);}catch{return {action:"no-source"};}\n const verified=','companions=readCompanionsV1(source,program);}catch{return {action:"no-source"};}\n const verified=')
edit(J,' if(held===body&&heldSchema===schemaBody){putReaderV1(directory);return {action:"current"};}',' if(held===body&&heldSchema===schemaBody&&companionsHeldV1(directory,companions)){putReaderV1(directory);return {action:"current"};}','heldSchema===schemaBody&&companionsHeldV1(directory,companions)){putReaderV1(directory);return {action:"current"}')
edit(J,'{try{putReaderV1(directory);writeAtomic(installedSchema,schemaBody);writeAtomic(installed,body);return {action:"restored"};}','{try{putReaderV1(directory);putCompanionsV1(directory,companions);writeAtomic(installedSchema,schemaBody);writeAtomic(installed,body);return {action:"restored"};}','putCompanionsV1(directory,companions);writeAtomic(installedSchema,schemaBody);writeAtomic(installed,body);return {action:"restored"}')
# refresh
edit(J,' try{program=readFileSync(join(source,"🟨️.mjs"),"utf8");schemaText=readFileSync(join(source,"🧬️schema","🔣️.json"),"utf8");schema=JSON.parse(schemaText);}catch{return {action:"no-source"};}',' let companions;\n try{program=readFileSync(join(source,"🟨️.mjs"),"utf8");schemaText=readFileSync(join(source,"🧬️schema","🔣️.json"),"utf8");schema=JSON.parse(schemaText);companions=readCompanionsV1(source,program);}catch{return {action:"no-source"};}','schema=JSON.parse(schemaText);companions=readCompanionsV1')
edit(J,' if(held===body&&heldSchema===schemaBody){putReaderV1(directory);sealGateV1(',' if(held===body&&heldSchema===schemaBody&&companionsHeldV1(directory,companions)){putReaderV1(directory);sealGateV1(','heldSchema===schemaBody&&companionsHeldV1(directory,companions)){putReaderV1(directory);sealGateV1(')
edit(J,'writeFileSync(join(candidate,"mesh.mjs"),body);writeFileSync(join(candidate,"mesh-schema.json"),schemaBody);putReaderV1(candidate);','writeFileSync(join(candidate,"mesh.mjs"),body);writeFileSync(join(candidate,"mesh-schema.json"),schemaBody);putCompanionsV1(candidate,companions);putReaderV1(candidate);','putCompanionsV1(candidate,companions);putReaderV1(candidate)')
edit(J,'  putReaderV1(directory);writeAtomic(installedSchema,schemaBody);writeAtomic(installed,body);\n  sealGateV1(entry,source,','  putReaderV1(directory);putCompanionsV1(directory,companions);writeAtomic(installedSchema,schemaBody);writeAtomic(installed,body);\n  sealGateV1(entry,source,','putCompanionsV1(directory,companions);writeAtomic(installedSchema,schemaBody);writeAtomic(installed,body);\n  sealGateV1')
print("ok")
