import {expect,test} from "bun:test";
import {mkdtempSync,mkdirSync,rmSync,writeFileSync,symlinkSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {Database} from "bun:sqlite";
import fixture from "./🔣️.json";
import {capturePersistentFundedRetirementRosterV1,classifyPersistentFundedRetirementRosterV1,requirePersistentFundedRetirementProjectedPathsV1} from "../🟦️.ts";

test("exact funded roster accepts only authenticated deletion prefixes",()=>{
 const root=mkdtempSync(join(tmpdir(),"funded-"));try{
 mkdirSync(join(root,"m"));for(const name of fixture.order.slice(0,3))writeFileSync(join(root,name),"x");
 const initial=capturePersistentFundedRetirementRosterV1(root);
 const db=new Database(":memory:");for(const name of fixture.order){const actual=capturePersistentFundedRetirementRosterV1(root),expected=db.query("select o.value name from json_each(?) o join json_each(?) a on json_extract(a.value,'$.name')=o.value order by o.key limit 1").get(JSON.stringify(fixture.order),JSON.stringify(actual)) as {name:string};expect(classifyPersistentFundedRetirementRosterV1(initial,actual)).toBe(expected.name);if(name)rmSync(join(root,name),{recursive:true});}db.close();
 expect(classifyPersistentFundedRetirementRosterV1(initial,initial.map((row,index)=>index?row:{...row,inode:row.inode+"1"}))).toBe("refuse");
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("unknown, linked and nonempty mount entries fail closed",()=>{
 const root=mkdtempSync(join(tmpdir(),"funded-"));try{mkdirSync(join(root,"m"));writeFileSync(join(root,"fixed.dmg"),"x");writeFileSync(join(root,"image.json"),"x");
 writeFileSync(join(root,"foreign"),"x");expect(()=>capturePersistentFundedRetirementRosterV1(root)).toThrow();rmSync(join(root,"foreign"));
 writeFileSync(join(root,"m","foreign"),"x");expect(()=>capturePersistentFundedRetirementRosterV1(root)).toThrow();rmSync(join(root,"m","foreign"));
 rmSync(join(root,"image.json"));symlinkSync("fixed.dmg",join(root,"image.json"));expect(()=>capturePersistentFundedRetirementRosterV1(root)).toThrow();
 expect(()=>requirePersistentFundedRetirementProjectedPathsV1("/"+"a".repeat(250),[""])).toThrow();
 }finally{rmSync(root,{recursive:true,force:true});}
});
