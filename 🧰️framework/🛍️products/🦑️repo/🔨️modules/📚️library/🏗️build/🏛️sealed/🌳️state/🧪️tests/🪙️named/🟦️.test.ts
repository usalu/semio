import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{createHash}from"node:crypto";
import{mkdirSync,mkdtempSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{dirname,join}from"node:path";
import{fileURLToPath}from"node:url";
import fixture from"./named.json"with{type:"json"};

const here=dirname(fileURLToPath(import.meta.url)),fresh=()=>mkdtempSync(join(tmpdir(),"named-"));

test("the names read through one small buffer equal the Python oracle, wherever a name is cut by the buffer",async()=>{
 const{namedContentsOfFileV1}=await import("../../🟦️.ts");
 const oracle=JSON.parse(spawnSync("python3",["-I",join(here,"🐍️.py"),here],{encoding:"utf8"}).stdout) as string[][],root=fresh();
 try{
  for(const[index,row]of fixture.cases.entries()){
   expect(oracle[index],row.name).toEqual(row.names);
   const file=join(root,index+".json");writeFileSync(file,row.text);
   for(const bytes of fixture.buffers)for(const shift of[0,1,31,76,77]){
    writeFileSync(file," ".repeat(shift)+row.text);
    const names=new Set<string>();namedContentsOfFileV1(file,Buffer.alloc(bytes),names);
    expect([...names].sort(),`${row.name} in ${bytes} shifted ${shift}`).toEqual(row.names);
   }
  }
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a collection over 256 MB of manifests holds less than 128 MB more than before it",()=>{
 const root=fresh();
 try{
  for(let entry=0;entry<4;entry++){
   const directory=join(root,"entry"+entry);mkdirSync(directory);
   for(let manifest=0;manifest<16;manifest++){
    const rows=Array.from({length:1024},(_,at)=>`{"path":"🧰️${"p".repeat(3900)}","sha256":"${createHash("sha256").update(`${entry}/${manifest}/${at}`).digest("hex")}"}`);
    writeFileSync(join(directory,createHash("sha256").update(`${entry}:${manifest}`).digest("hex")+".json"),`{"files":[${rows.join(",")}]}`);
   }
  }
  const promotion=join(here,"..","..","..","📤️promotion","🟦️.ts");
  const program=`const{collectNamedContentsV1}=await import(${JSON.stringify(promotion)});Bun.gc(true);const before=process.memoryUsage.rss();collectNamedContentsV1(process.argv[1],Date.now());console.log(Math.round((process.memoryUsage.rss()-before)/1048576));`;
  const run=spawnSync(process.execPath,["-e",program,root],{encoding:"utf8"});
  expect(run.status,run.stderr).toBe(0);
  expect(Number(run.stdout.trim()),"megabytes grown").toBeLessThan(128);
 }finally{rmSync(root,{recursive:true,force:true});}
},120_000);
