import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdtempSync,mkdirSync,writeFileSync,lstatSync,rmSync,symlinkSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {nxAuthorizerMemoDirectoriesV1,verifyNxAuthorizerMemoDirectoriesV1} from "../../🧊️memo/🟦️.ts";
import cases from "./ancestor-identity.json" with {type:"json"};

test("captures exact ordinary source ancestor identities",async()=>{
 const base=mkdtempSync(join(tmpdir(),"authorizer-dirs-"));using db=new Database(":memory:");
 try{mkdirSync(join(base,"alpha","deep"),{recursive:true});writeFileSync(join(base,"plain"),"x");
  for(const row of cases){const actual=await nxAuthorizerMemoDirectoriesV1(base,row.paths);
   if(!row.present){expect(actual,row.name).toBeUndefined();continue;}
   const oracle=db.query("with recursive dirs(path,rest) as (select '',value from json_each(?1) union all select case when path='' then substr(rest,1,instr(rest,'/')-1) else path||'/'||substr(rest,1,instr(rest,'/')-1) end,substr(rest,instr(rest,'/')+1) from dirs where instr(rest,'/')>0) select distinct path from dirs order by cast(path as blob)").all(JSON.stringify(row.paths)) as {path:string}[];
   expect(oracle.map(x=>x.path),row.name).toEqual(row.directories);expect(actual!.map(x=>x.path),row.name).toEqual(row.directories);
   for(const entry of actual!){const stat=lstatSync(join(base,entry.path),{bigint:true});expect([entry.dev,entry.ino]).toEqual([String(stat.dev),String(stat.ino)]);}
   const memo={directories:actual,manifest:{sources:row.paths.map(path=>({path}))}},signal=new AbortController().signal;
   expect(await verifyNxAuthorizerMemoDirectoriesV1(base,memo as never,signal)).toBe(true);
   expect(await verifyNxAuthorizerMemoDirectoriesV1(base,{...memo,directories:actual!.slice(1)} as never,signal)).toBe(false);
  }
  const traversal=cases.find(row=>row.name==="parent traversal")!,directories=["",".."].map(path=>{const stat=lstatSync(join(base,path||"."),{bigint:true});return{path,dev:String(stat.dev),ino:String(stat.ino)};});
  const forged={directories,manifest:{sources:traversal.paths.map(path=>({path}))}},expected=db.query("select instr(?1,'../')=0 as allowed").get(traversal.paths[0]) as {allowed:number};
  expect(Boolean(expected.allowed)).toBe(traversal.present);expect(await verifyNxAuthorizerMemoDirectoriesV1(base,forged as never,new AbortController().signal)).toBe(Boolean(expected.allowed));
  if(process.platform!=="win32"){symlinkSync(join(base,"alpha"),join(base,"link"));expect(await nxAuthorizerMemoDirectoriesV1(base,["link/a.ts"])).toBeUndefined();}
 }finally{rmSync(base,{recursive:true,force:true});}
});
