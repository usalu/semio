/** 🧩️ The import closure of the fleet gate program and its installation: the relative imports of the gate and, transitively, of every companion (re-exports included, JSON excluded, cycle-safe, inside the mesh directory), read from the source directory and installed beside the gate by staging, so that a gate that runs by plain node from its own directory never meets an import it does not hold and a later import of the gate is installed without touching this file. The rules are those of the boot entry's `gateClosureV1` (the equivalence is a test); this module has no top-level await and no import outside node, so the gate carries it in its own closure.
 * @see ../../🥾️entry/🟨️.mjs */
import {randomBytes} from "node:crypto";
import {existsSync,mkdirSync,readFileSync,realpathSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {dirname,join,posix,resolve} from "node:path";
import {fileURLToPath} from "node:url";

/** 📍️ The file of this module, which the boot program installs beside itself so that its own import of the module resolves where it runs. */
export const gateClosureFileV1=fileURLToPath(import.meta.url);

/** 💽️ The one companion path that is not part of the closure: the statfs reader, which is installed by its own port from the sealed tree (the file in the mesh directory is a shim of the source tree). */
export const gateReaderPathV1="💽️statfs/🟨️.mjs";

/** 🧩️ The relative non-JSON imports of the gate program, with `/` separators: static imports with a from clause and dynamic imports of a literal specifier, static ones first. */
export const gateCompanionsV1=program=>[...new Set([...program.matchAll(/^import [^\n]*? from "\.\/([^"\n]+)"/gmu),...program.matchAll(/\bimport\(\s*(?:"\.\/([^"\n]+)"|'\.\/([^'\n]+)')\s*\)/gu)].map(match=>match[1]??match[2]).filter(path=>!path.endsWith(".json")&&path!==gateReaderPathV1))];

/** 🧩️ The whole transitive relative import closure of the gate in discovery order, static and dynamic literal imports alike; `read(path)` answers the text of a companion by its path relative to the mesh directory. */
export const gateClosureV1=(program,read)=>{
 const found=[],queue=gateCompanionsV1(program).map(path=>posix.normalize(path));
 while(queue.length){
  const path=queue.shift();
  if(path.startsWith("..")||path===gateReaderPathV1||found.includes(path))continue;
  found.push(path);
  const text=read(path);
  for(const match of [...text.matchAll(/^(?:import|export)\b[^\n]*? from "(\.{1,2}\/[^"\n]+)"/gmu),...text.matchAll(/\bimport\(\s*(?:"(\.{1,2}\/[^"\n]+)"|'(\.{1,2}\/[^'\n]+)')\s*\)/gu)]){const next=posix.normalize(posix.join(posix.dirname(path),match[1]??match[2]));if(!next.endsWith(".json"))queue.push(next);}
 }
 return found;
};

/** 📖️ The companions of the gate program of `source`: path and text of every file of its closure. */
export const gateClosureRowsV1=(source,program)=>{
 const read=path=>readFileSync(join(source,...path.split("/")),"utf8");
 return gateClosureV1(program,read).map(path=>({path,text:read(path)}));
};

/** 📦️ Installs the companions by staging: every top-level folder is written whole beside its target and swapped in by renames (the old one is moved aside first and removed after), a top-level file by one atomic write, so a gate never sees half a folder. */
export const installGateClosureV1=(directory,rows)=>{
 const tops=new Map();
 for(const row of rows){const [top,...rest]=row.path.split("/");if(rest.length===0)tops.set(top,null);else{if(!tops.has(top))tops.set(top,[]);if(tops.get(top)!==null)tops.get(top).push({path:rest.join("/"),text:row.text});}}
 for(const [top,inner] of tops){
  const target=join(directory,top),mark=randomBytes(6).toString("hex");
  if(inner===null){const temporary=`${target}.${mark}.tmp`;mkdirSync(dirname(target),{recursive:true});try{writeFileSync(temporary,rows.find(row=>row.path===top).text);renameSync(temporary,target);}catch(error){rmSync(temporary,{force:true});throw error;}continue;}
  const stage=join(directory,`.stage-${mark}`),old=join(directory,`.old-${mark}`);
  try{
   for(const row of inner){const file=join(stage,...row.path.split("/"));mkdirSync(dirname(file),{recursive:true});writeFileSync(file,row.text);}
   const held=existsSync(target);if(held)renameSync(target,old);
   try{renameSync(stage,target);}catch(error){if(held)renameSync(old,target);throw error;}
  }finally{rmSync(stage,{recursive:true,force:true});rmSync(old,{recursive:true,force:true});}
 }
};

/** 🩹️ Gives the gate of `directory` the companions of its import closure that it lacks, from the synced tree `source` (the mesh folder of the worktree): the closure is read from the installed `mesh.mjs` itself (a file is looked up in the directory first, then in the source), so the gate that crashes at an import heals exactly the import it crashes at; a top-level folder with a missing file is installed whole by staging. Answers `{action,installed}` with `action` `healed`, `current`, `absent` (no gate text), `source-incomplete` (the source lacks a file the gate imports; nothing is changed) or `same` (directory and source are one folder). Never throws. */
export const healGateClosureV1=({directory,source})=>{
 try{
  const installedProgram=join(directory,"mesh.mjs");
  if(!existsSync(installedProgram))return {action:"absent",installed:[]};
  if(resolve(directory)===resolve(source))return {action:"same",installed:[]};
  const text=readFileSync(installedProgram,"utf8");
  const wanted=gateClosureV1(text,path=>{for(const base of [directory,source])try{return readFileSync(join(base,...path.split("/")),"utf8");}catch{}throw Error(path);});
  const missing=wanted.filter(path=>!existsSync(join(directory,...path.split("/"))));
  if(missing.length===0)return {action:"current",installed:[]};
  const tops=new Set(missing.map(path=>path.split("/")[0]));
  const rows=wanted.filter(path=>tops.has(path.split("/")[0])).map(path=>({path,text:readFileSync(join(source,...path.split("/")),"utf8")}));
  installGateClosureV1(directory,rows);
  return {action:"healed",installed:missing};
 }catch{return {action:"source-incomplete",installed:[]};}
};

const entryOfV1=(()=>{try{return process.argv[1]===undefined?undefined:realpathSync(process.argv[1]);}catch{return undefined;}})();
if(entryOfV1!==undefined&&entryOfV1===realpathSync(gateClosureFileV1)&&process.argv[2]==="heal"){
 process.stdout.write(`${JSON.stringify(healGateClosureV1({directory:process.argv[3],source:process.argv[4]}))}\n`);
}
