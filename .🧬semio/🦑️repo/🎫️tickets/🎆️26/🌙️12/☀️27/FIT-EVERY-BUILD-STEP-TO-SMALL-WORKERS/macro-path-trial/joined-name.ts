/** 🏷️ The digest the cache program carries on a Mac whose `script.ts` is its own text joined with the macro repair: seals live into an empty folder, checks live's digest from the sealed files, then puts the joined text in. usage, from the checkout root: bun joined-name.ts <own text> */
import {createHash} from "node:crypto";
import {mkdtempSync,readFileSync,readdirSync,realpathSync,rmSync,statSync} from "node:fs";
import {tmpdir} from "node:os";
import {join,relative} from "node:path";
const hash=(bytes:string|Buffer)=>createHash("sha256").update(bytes).digest("hex"),root=mkdtempSync(join(realpathSync(tmpdir()),"joined-name-"));
const U="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/";
let own=readFileSync(process.argv[2]!,"utf8");
for(const [at,line] of [['import {pathSensitiveV1} from "./🧭️remap/🔍️embedding/🟦️.ts";\n','import {unwrittenOutDirectoryEnvironmentV1} from "./🧭️remap/🫥️unwritten/🟦️.ts";\n']] as const){if(own.split(at).length!==2)throw Error("import line");own=own.replace(at,()=>at+line);}
const second=" assertLaneOwnedV1(settings.root,environment);\n const cargoCwd=cwd,";if(own.split(second).length!==2)throw Error("second line");own=own.replace(second,()=>" environment=unwrittenOutDirectoryEnvironmentV1(environment);\n"+second);
console.log("joined text",hash(own).slice(0,12));
try{
 const launch=await import(join(process.cwd(),U,"🚪️launch/🟦️.ts")),sealed=launch.sealedUnitCacheV1(root),files:string[]=[];
 const walk=(folder:string)=>{for(const name of readdirSync(folder)){const path=join(folder,name);if(statSync(path).isDirectory())walk(path);else files.push(path);}};walk(sealed.directory);
 console.log("sealed",sealed.digest,"files",sealed.files,"found",files.length,files.map(path=>relative(sealed.directory,path)).filter(path=>!path.includes("/")).join(" "));
 const digest=(swap:boolean)=>{const rows=files.map(path=>({path:relative(sealed.directory,path).normalize("NFC"),raw:relative(sealed.directory,path),bytes:readFileSync(path)})).filter(row=>row.raw.includes("/"));
  const orders={plain:(a:string,b:string)=>a<b?-1:1,locale:(a:string,b:string)=>a.localeCompare(b)};
  return Object.fromEntries(Object.entries(orders).map(([name,order])=>[name,hash([...rows].sort((a,b)=>order(a.raw,b.raw)).map(row=>`${row.raw}\0${hash(swap&&row.raw.endsWith("🗃️unit-cache/📜️script.ts")?own:row.bytes)}\n`).join("")).slice(0,sealed.digest.length)]));};
 console.log("live again",JSON.stringify(digest(false)));console.log("joined",JSON.stringify(digest(true)));
 const base=process.argv[3];if(base){
  const old=(name:string)=>readFileSync(join(base,name)),rows=files.map(path=>({path:relative(sealed.directory,path),bytes:readFileSync(path)})).filter(row=>row.path.includes("/"));
  const name=(change:(row:{path:string;bytes:Buffer})=>Buffer|string|undefined)=>hash(rows.map(row=>({path:row.path,bytes:change(row)})).filter(row=>row.bytes!==undefined).sort((x,y)=>x.path<y.path?-1:1).map(row=>`${row.path}\0${hash(row.bytes!)}\n`).join("")).slice(0,sealed.digest.length);
  const before=(script:Buffer)=>name(row=>row.path.includes("🫥️unwritten/")?undefined:row.path.endsWith("🗃️unit-cache/📜️script.ts")?script:row.path.endsWith("🗃️unit-cache/📜️core.ts")?old("core.ts"):row.bytes);
  console.log("live before the landing",before(old("script.ts")));console.log("own text before the landing",before(readFileSync(process.argv[2]!)));
 }
}finally{rmSync(root,{recursive:true,force:true});}
