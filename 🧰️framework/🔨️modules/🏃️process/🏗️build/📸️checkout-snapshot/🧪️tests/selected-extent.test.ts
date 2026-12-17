import {test,expect} from "bun:test";
import {createHash} from "node:crypto";
import {chmodSync,existsSync,lstatSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,realpathSync,renameSync,rmSync,symlinkSync,truncateSync,writeFileSync} from "node:fs";
import {dirname,join,relative} from "node:path";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {checkoutSnapshotBaseV1,checkoutSnapshotIdV1,checkoutSnapshotProtocolV1,withExistingCheckoutExtentV1,requireCheckoutExtentV1} from "../🟦️.ts";
import schema from "../🧬️schema/extent.json";
import fixture from "./selected-extent.json";

const digest=(bytes:string|Buffer)=>createHash("sha256").update(bytes).digest("hex");
const protocol=checkoutSnapshotProtocolV1();
const source="framework/launcher/go";
const file=source+"/main.go";
const packages=source+"/pkg";
const candidates="framework/launcher/cases";
const maximum=schema.definitions.Policy.const.maximumFileBytes;
const entries=fixture.selection.entries as {path:string;kind:"file"|"directory";required:boolean}[];
const select=(name:string)=>entries.some(row=>name===row.path||row.kind==="directory"&&name.startsWith(row.path+"/"));

function write(root:string,path:string,body:string){
 const target=join(root,path);mkdirSync(dirname(target),{recursive:true});writeFileSync(target,body);
}

function oracle(root:string,rows:ReadonlyMap<string,readonly [string,string]>):boolean{
 const db=new Database(":memory:");
 try{
  db.exec("create table expected(path text primary key, kind text, digest text); create table actual(path text primary key, kind text, digest text); create table required(path text primary key)");
  const expected=db.query("insert or ignore into expected values (?1,?2,?3)");
  for(const [name,[kind,hash]] of rows){
   if(select(name))expected.run(name,kind,hash);
   for(let dir=dirname(name).replaceAll("\\","/");dir!==".";dir=dirname(dir).replaceAll("\\","/"))if(select(dir))expected.run(dir,"directory","");
  }
  for(const row of entries)if(row.required)db.run("insert into required values (?)",[row.path]);
  const actual=db.query("insert into actual values (?1,?2,?3)");
  const visit=(path:string)=>{
   const name=relative(root,path).replaceAll("\\","/");
   if(!existsSync(path)&&!readdirSync(dirname(path)).includes(path.split(/[\\/]/u).at(-1)!))return;
   const facts=lstatSync(path);
   if(facts.isSymbolicLink()||realpathSync(path)!==path){actual.run(name,"link","");return;}
   if(facts.isDirectory()){actual.run(name,"directory","");for(const child of readdirSync(path))visit(join(path,child));return;}
   actual.run(name,"file",facts.size>maximum?"oversized":digest(readFileSync(path)));
  };
  for(const row of entries)visit(join(root,row.path));
  return (db.query(`select not exists(select * from actual except select * from expected)
   and not exists(select * from expected except select * from actual)
   and not exists(select path from required except select path from actual)
   and not exists(select path from actual where kind='link') as accepted`).get() as {accepted:number}).accepted===1;
 }finally{db.close();}
}

test("held checkout proves only its selected physical files and closed directories",async()=>{
 expect(new Ajv({strict:false}).validate(schema,fixture.selection)).toBe(true);
 const output=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!output)throw Error("Ticket output required");
 const base=realpathSync(mkdtempSync(join(output,"extent-"))),previous=process.env.SEMIO_LAND_CACHE;
 process.env.SEMIO_LAND_CACHE=join(base,"land");
 try{
  for(const [index,[mutation,expected]] of fixture.cases.entries()){
   const origin=join(base,"live"+index);mkdirSync(origin);
   const rows=new Map(Object.entries(fixture.files).map(([name,value])=>[name,["file",digest(value)] as const]));
   if(mutation==="absent-case-root")rows.delete(candidates+"/ready/case.go");
   if(mutation==="optional-directory-appears")rows.delete(candidates+"/ready/case.go");
   if(mutation==="missing-required")rows.delete("project.json");
   if(mutation==="selected-link")rows.set(source+"/redirect",["link","pkg"]);
   const ledger=[...rows].sort(([a],[b])=>Buffer.compare(Buffer.from(a),Buffer.from(b))).map(([name,[kind,value]])=>kind==="file"?"f\t"+name+"\t"+value+"\t-\n":"l\t"+name+"\t"+value+"\n").join("");
   const sha=digest(ledger),id=checkoutSnapshotIdV1(sha),snapshotBase=checkoutSnapshotBaseV1(origin),root=join(snapshotBase,id);
   mkdirSync(root,{recursive:true});
   const immutable=(name:string,body:string)=>{write(root,name,body);if(process.platform!=="win32")chmodSync(join(root,name),0o444);};
   for(const [name,[kind]] of rows)if(kind==="file")immutable(name,fixture.files[name as keyof typeof fixture.files]);
   write(root,protocol.rowsName,ledger);
   write(root,protocol.receiptName,JSON.stringify({version:1,origin,digest:sha,files:rows.size-Number(mutation==="selected-link"),links:Number(mutation==="selected-link"),bytes:0}));
   const update=(name:string,body:string)=>{const target=join(root,name);if(existsSync(target)&&process.platform!=="win32")chmodSync(target,0o644);write(root,name,body);};
   switch(mutation){
    case "unrelated-edit":update("unrelated/base.go","changed");mkdirSync(join(root,"unrelated","extra"));break;
    case "extra-file":update(source+"/extra.go","package launcher");break;
    case "nested-module":update(packages+"/go.mod","module example.test/nested");break;
    case "extra-empty-directory":mkdirSync(join(root,source,"empty"));break;
    case "absent-file-appears":update("go.work","go 1.26");break;
    case "optional-directory-appears":mkdirSync(join(root,candidates));break;
    case "change-bytes":update(file,"changed");break;
    case "missing-recorded-leaf":rmSync(join(root,file));break;
    case "replace-directory-with-file":rmSync(join(root,packages),{recursive:true});update(packages,"file");break;
    case "symlink-ancestor":renameSync(join(root,"framework"),join(root,"alias"));symlinkSync(join(root,"alias"),join(root,"framework"),"junction");break;
    case "selected-link":symlinkSync(join(root,packages),join(root,source,"redirect"),"junction");break;
    case "oversized-file":if(process.platform!=="win32")chmodSync(join(root,file),0o644);truncateSync(join(root,file),maximum+1);break;
   }
   const signal=new AbortController();
   if(mutation==="cancelled")signal.abort(Error("fixture cancelled"));
   let calls=0,retained:unknown,result:string;
   try{
    const value=await withExistingCheckoutExtentV1(mutation==="wrong-origin"?base:origin,root,mutation==="different-digest"?"0".repeat(64):sha,{version:1,entries},signal.signal,async extent=>{
     calls++;retained=extent;
     expect(readdirSync(join(snapshotBase,protocol.holdersName,id)).length).toBe(1);
     expect((await requireCheckoutExtentV1(extent)).digest).toBe(sha);
     if(mutation==="cancelled-during-use"){signal.abort(Error("fixture cancelled"));await requireCheckoutExtentV1(extent);}
     if(mutation==="mid-use-edit"){
      update(packages+"/go.mod","module example.test/nested");
      expect(oracle(root,rows)).toBe(false);
      await requireCheckoutExtentV1(extent);
     }
     return "accept";
    });
    result=value??"decline";
   }catch(error){
    if(signal.signal.aborted){expect(error,mutation).toBe(signal.signal.reason);result="cancelled";}
    else if(mutation==="mid-use-edit")result="changed";
    else if(mutation==="different-digest"||mutation==="wrong-origin")result="error";
    else throw error;
   }
   expect(result,mutation).toBe(expected);
   expect(calls,mutation).toBe(expected==="accept"||expected==="changed"||mutation==="cancelled-during-use"?1:0);
   if(expected==="accept"||expected==="decline")expect(oracle(root,rows),mutation).toBe(expected==="accept");
   if(retained!==undefined)await expect(requireCheckoutExtentV1(retained)).rejects.toThrow();
   await expect(requireCheckoutExtentV1({root,digest:sha})).rejects.toThrow();
   const holders=join(snapshotBase,protocol.holdersName,id);
   if(existsSync(holders))expect(readdirSync(holders)).toHaveLength(0);
  }
 }finally{
  if(previous===undefined)delete process.env.SEMIO_LAND_CACHE;else process.env.SEMIO_LAND_CACHE=previous;
  rmSync(base,{recursive:true,force:true});
 }
},30000);
