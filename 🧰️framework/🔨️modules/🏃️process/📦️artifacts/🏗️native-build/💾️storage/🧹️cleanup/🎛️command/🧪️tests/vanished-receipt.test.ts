import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import fixture from "./vanished-receipt.json" with {type:"json"};
import {observeNativeReceiverPairV1} from "../🟦️.ts";

/** 🩹️ A receiver whose receipt, backing or mount point is missing is `vanished` (born anew by the strict opener), never a raw ENOENT; the verdict equals an independent SQL oracle over the same layout. */
test("a receiver member that vanished is observed as vanished instead of failing with ENOENT",()=>{
 const parent=realpathSync(mkdtempSync(join(tmpdir(),"semio-vanished-"))),db=new Database(":memory:");
 try{
  for(const sample of fixture){
   const directory=join(parent,sample.id);
   if(sample.layout!==null){mkdirSync(directory);for(const entry of sample.layout){const at=join(directory,entry);if(entry.endsWith("/"))mkdirSync(at);else writeFileSync(at,entry==="image.json"?"{}\n":"x");}}
   const has=(name:string)=>sample.layout?.includes(name)?1:0,oracle=db.query("SELECT CASE WHEN ?1+?2+?3=3 THEN 'present' ELSE 'vanished' END AS verdict").get(has("fixed.dmg"),has("image.json"),has("m/")) as {verdict:string};
   const seen=observeNativeReceiverPairV1(directory,join(directory,"fixed.dmg"),join(directory,"image.json"),join(directory,"m"),4096);
   expect(seen==="vanished"?"vanished":"present",sample.id).toBe(oracle.verdict);
   expect(seen==="vanished",sample.id).toBe(sample.vanished);
  }
 }finally{db.close();rmSync(parent,{recursive:true,force:true});}
});

test("a fault that is no vanished member still propagates",()=>{
 const parent=realpathSync(mkdtempSync(join(tmpdir(),"semio-vanished-")));
 try{
  const directory=join(parent,"torn");mkdirSync(join(directory,"m"),{recursive:true});writeFileSync(join(directory,"fixed.dmg"),"x");mkdirSync(join(directory,"image.json"));
  expect(()=>observeNativeReceiverPairV1(directory,join(directory,"fixed.dmg"),join(directory,"image.json"),join(directory,"m"),4096)).toThrow("Bounded original image retirement record required");
 }finally{rmSync(parent,{recursive:true,force:true});}
});
