import assert from "node:assert/strict";
import {createTwoFilesPatch} from "diff";
import Ajv2020 from "ajv/dist/2020.js";
import {Database} from "bun:sqlite";
import {mkdtemp,mkdir,writeFile,symlink,rm,chmod} from "node:fs/promises";
import {resolve,dirname,join} from "node:path";
import {pathToFileURL} from "node:url";

const path="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🐙️semio/🗄️store/🟦️.ts";
const sha=(s:string)=>new Bun.CryptoHasher("sha256").update(s).digest("hex");
const original=await Bun.file(path).text();
assert.equal(sha(original),"09711aa63dd26956d147b8777bd7317625be4cf262aeb37d89f48735ef3dc2c6");
const start=original.indexOf(" /** 📸️ Reads the outputs a task declared");
const end=original.indexOf(" /** ♻️ Replaces the workspace",start);
assert(start>0&&end>start);
const section=original.slice(start,end);
const signature=" async capture(workspace:string,task:string,key:string,patterns:readonly string[],copy:boolean,signal?:AbortSignal):Promise<{entry:SemioEntryV1;missing:string[]}>{";
const copy='if(copy)try{await stat(this.blob(sha));}catch{await this.place(this.blob(sha),temporary=>copyFile(source,temporary,constants.COPYFILE_FICLONE));}';
assert.equal(section.split(signature).length,2);
assert.equal(section.split(copy).length,2);
const observer=section.replace(signature,"export async function observeSemioOutputsV1(workspace:string,task:string,key:string,patterns:readonly string[],signal?:AbortSignal,publish?:(source:string,sha:string)=>Promise<void>):Promise<{entry:SemioEntryV1;missing:string[]}>{").replace(copy,"if(publish)await publish(source,sha);");
const method=` /** 📸️ Captures declared outputs through the shared observer. */
 async capture(workspace:string,task:string,key:string,patterns:readonly string[],copy:boolean,signal?:AbortSignal):Promise<{entry:SemioEntryV1;missing:string[]}>{
  return observeSemioOutputsV1(workspace,task,key,patterns,signal,copy?async(source,sha)=>{try{await stat(this.blob(sha));}catch{await this.place(this.blob(sha),temporary=>copyFile(source,temporary,constants.COPYFILE_FICLONE));}}:undefined);
 }
`;
const anchor="/** 🗄️ The local content-addressed action cache:";
assert.equal(original.split(anchor).length,2);
const candidate=(original.slice(0,start)+method+original.slice(end)).replace(anchor,observer+"\n"+anchor);
await Bun.write(new URL("./🗑️generated/noncache-observer.patch",import.meta.url),createTwoFilesPatch(path,path,original,candidate,"baseline","candidate"));
const baseline=await import(pathToFileURL(resolve(path)).href);
const abs=resolve(path);
const linked=candidate.replace(/from\s+(["'])(\.{1,2}\/[^"']+)\1/g,(_all,quote,specifier)=>"from "+quote+pathToFileURL(resolve(dirname(abs),specifier)).href+quote);
const compiled=new Bun.Transpiler({loader:"ts"}).transformSync(linked);
const staged=await import("data:text/javascript;base64,"+Buffer.from(compiled).toString("base64"));
const tmp=await mkdtemp(resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/🗑️generated/obs-"));
try {
 const work=join(tmp,"work"),oldDir=join(tmp,"old"),newDir=join(tmp,"new");
 await mkdir(join(work,"p","dir"),{recursive:true});
 await writeFile(join(work,"p","dir","a.txt"),"alpha");
 await writeFile(join(work,"p","dir","b.txt"),"beta");
 await chmod(join(work,"p","dir","a.txt"),0o755);
 let linked=true;try{await symlink("a.txt",join(work,"p","dir","link"));}catch(error){if(process.platform!=="win32"||!["EPERM","EACCES","ENOTSUP"].includes((error as NodeJS.ErrnoException).code??""))throw error;linked=false;}
 const patterns=["p/dir","p/dir/a.txt","p/absent","p/*.notfound"];
 const key="0".repeat(64),old=new baseline.SemioStoreV1(oldDir),fresh=new staged.SemioStoreV1(newDir);
 const actual=await staged.observeSemioOutputsV1(work,"fixture",key,patterns);
 const previous=await old.capture(work,"fixture",key,patterns,false);
 const delegated=await fresh.capture(work,"fixture",key,patterns,false);
 assert.deepEqual(actual,previous);assert.deepEqual(delegated,previous);
 const copy=await fresh.capture(work,"fixture",key,patterns,true);
 const oldCopy=await old.capture(work,"fixture",key,patterns,true);
 assert.deepEqual(copy,oldCopy);assert.deepEqual(copy,previous);
 for(const row of copy.entry.files)if(row.kind==="file")assert.deepEqual(await Bun.file(fresh.blob(row.sha256)).arrayBuffer(),await Bun.file(old.blob(row.sha256)).arrayBuffer());
 const validate=new Ajv2020().compile({type:"object",required:["entry","missing"],properties:{missing:{type:"array",items:{type:"string"}},entry:{type:"object",required:["version","task","key","files","digest"],properties:{version:{const:1},task:{const:"fixture"},key:{const:key},digest:{type:"string",pattern:"^[a-f0-9]{64}$"},files:{type:"array",minItems:linked?4:3}}}}});
 assert(validate(actual));
 const db=new Database(":memory:");
 db.exec("CREATE TABLE expected(path TEXT PRIMARY KEY,kind TEXT)");
 for(const row of [["p/dir","directory"],["p/dir/a.txt","file"],["p/dir/b.txt","file"],...(linked?[["p/dir/link","symlink"]]:[])])db.run("INSERT INTO expected VALUES (?,?)",row);
 const rows=db.query("SELECT path,kind FROM expected ORDER BY path").all();
 db.exec("CREATE TABLE observed(path TEXT,kind TEXT,executable INTEGER,sha TEXT,link TEXT)");
 for(const file of actual.entry.files)db.run("INSERT INTO observed VALUES (?,?,?,?,?)",[file.path,file.kind,+!!(file.mode&0o111),file.sha256??null,file.link??null]);
 const observed=db.query("SELECT * FROM observed ORDER BY path").all() as {path:string;kind:string;executable:number;sha:string|null;link:string|null}[];
 const canonical=JSON.stringify(observed.map(row=>({kind:row.kind,...(row.link===null?{}:{link:row.link}),path:row.path,...(row.sha===null?{}:{sha:row.sha}),x:!!row.executable})));
 assert.equal(actual.entry.digest,sha(canonical));
 assert.deepEqual(actual.entry.files.map(({path,kind}:{path:string;kind:string})=>({path,kind})),rows);
 assert.deepEqual(actual.missing,["p/absent"]);
 const abort=new AbortController();abort.abort(Error("stop"));
 for(const fn of [()=>old.capture(work,"fixture",key,patterns,false,abort.signal),()=>staged.observeSemioOutputsV1(work,"fixture",key,patterns,abort.signal)]) await assert.rejects(fn,/stop/);
 console.log(JSON.stringify({base:sha(original),candidate:sha(candidate),fileCount:actual.entry.files.length,digest:actual.entry.digest,oracle:"SQLite + AJV",status:"passed"}));
} finally { await rm(tmp,{recursive:true,force:true}); }

export {candidate};
