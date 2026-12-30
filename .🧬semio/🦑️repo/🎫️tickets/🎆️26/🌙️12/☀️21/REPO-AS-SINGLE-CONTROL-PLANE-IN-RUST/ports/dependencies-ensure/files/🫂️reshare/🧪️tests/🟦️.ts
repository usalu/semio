import{expect,test}from"bun:test";
import{chmodSync,mkdirSync,mkdtempSync,readFileSync,rmSync,statSync,utimesSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{dirname,join}from"node:path";
import{reshareDonorsV1,reshareRestoredUnitV1}from"../🟦️.ts";
import cases from "./🔣️.json" with {type:"json"};

const python=process.env.SEMIO_TEST_PYTHON_BINARY??(process.platform==="win32"?"python":"python3"),oracle=join(import.meta.dir,"🐍️.py");
const content=(spec:Readonly<{seed:number;bytes:number}>):Uint8Array=>Uint8Array.from({length:spec.bytes},(_,at)=>(spec.seed*31+at*7+(at>>8))%256);
const ask=(...args:string[]):string=>{const answer=Bun.spawnSync([python,"-I",oracle,...args]);expect(answer.exitCode,answer.stderr.toString()).toBe(0);return answer.stdout.toString();};

test("a restored unit shares again what a donor holds, and keeps bytes, mode and times",async()=>{
 const store=mkdtempSync(join(tmpdir(),"reshare-")),donor=join(store,"a"),restored=join(store,"b"),empty=join(store,"c"),when=new Date(1_700_000_000_000);
 try{
  for(const row of cases.files)for(const[root,spec]of[[donor,row.donor],[restored,row.restored]]as const){
   if(spec===null)continue;
   const path=join(root,cases.unit,row.path);mkdirSync(dirname(path),{recursive:true});writeFileSync(path,content(spec));chmodSync(path,row.mode);utimesSync(path,when,when);
  }
  mkdirSync(empty);
  expect(reshareDonorsV1(restored)).toEqual([donor]);
  const paths=cases.files.map(row=>join(restored,cases.unit,row.path)),before=paths.map(path=>({mode:statSync(path).mode,time:statSync(path).mtimeMs,bytes:readFileSync(path)}));
  const result=await reshareRestoredUnitV1(restored,cases.unit,reshareDonorsV1(restored),()=>{});
  const shared=cases.files.filter(row=>row.shared);
  expect(result).toEqual({files:shared.length,bytes:shared.reduce((sum,row)=>sum+row.restored.bytes,0)});
  expect(paths.map(path=>({mode:statSync(path).mode,time:statSync(path).mtimeMs,bytes:readFileSync(path)}))).toEqual(before);
  if(process.platform==="darwin"){
   const sizes=JSON.parse(ask("measure",...paths))as number[];
   for(const[index,row]of cases.files.entries())if(row.restored.bytes>0)expect(sizes[index]===0,row.path).toBe(row.shared);
  }
  await expect(reshareRestoredUnitV1(restored,cases.unit,[donor],()=>{throw Error("cancelled");})).rejects.toThrow("cancelled");
  expect(ask()).toContain("oracle agrees");
 }finally{rmSync(store,{recursive:true,force:true});}
});
