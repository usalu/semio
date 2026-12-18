import {afterEach,expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {Database} from "bun:sqlite";
import cases from "./🔣️.json" with {type:"json"};
import {abandonedBirthVerdictV1,hostSpaceBirthFailureV1,observeAbandonedBirthV1,retireAbandonedBirthV1} from "../🟦️.ts";

const roots:string[]=[];
afterEach(()=>{for(const root of roots.splice(0))rmSync(root,{recursive:true,force:true});});
const base=()=>{const root=realpathSync(mkdtempSync(join(tmpdir(),"abandoned-birth-")));roots.push(root);return root;};

test("the verdict of an aborted birth equals the independent oracle of every row",()=>{
 const db=new Database(":memory:");
 try{for(const row of cases){
  const oracle=db.query("select case when ?1=0 and ?2=0 and ?3=0 then 'remove' else 'keep' end as verdict").get(Number(row.existedBefore),Number(row.receipt),Number(row.mounted)) as {verdict:string};
  expect(abandonedBirthVerdictV1(row),row.name).toBe(row.expected as "remove"|"keep");expect(oracle.verdict,row.name).toBe(row.expected);
 }}finally{db.close();}
});

test("a receiptless backing this process created is removed at once, a published image and a folder of an earlier process stay",()=>{
 const root=base(),fresh=join(root,"o"),published=join(root,"p"),earlier=join(root,"s");
 for(const directory of [fresh,published,earlier]){mkdirSync(directory);writeFileSync(join(directory,"fixed.dmg"),"x");}
 writeFileSync(join(published,"image.json"),"{}");
 expect(observeAbandonedBirthV1(fresh,false)).toEqual({existedBefore:false,receipt:false,backing:true,mounted:false});
 expect(retireAbandonedBirthV1(fresh,false)).toBe(true);expect(existsSync(fresh)).toBe(false);
 expect(retireAbandonedBirthV1(published,false)).toBe(false);expect(existsSync(join(published,"fixed.dmg"))).toBe(true);
 expect(retireAbandonedBirthV1(earlier,true)).toBe(false);expect(existsSync(join(earlier,"fixed.dmg"))).toBe(true);
 expect(retireAbandonedBirthV1(join(root,"never"),false)).toBe(true);
});

test("only a host-space failure of the birth, also inside an aggregate, retires the folder of the birth",()=>{
 const refusal=Object.assign(new Error("refused"),{key:"nativeBuild.image-host-free-insufficient"});
 expect(hostSpaceBirthFailureV1(refusal)).toBe(true);
 expect(hostSpaceBirthFailureV1(Object.assign(new Error("full"),{code:"ENOSPC"}))).toBe(true);
 expect(hostSpaceBirthFailureV1(Object.assign(new Error("fit"),{code:"image-does-not-fit-host"}))).toBe(true);
 expect(hostSpaceBirthFailureV1(new AggregateError([new Error("x"),refusal],"both"))).toBe(true);
 expect(hostSpaceBirthFailureV1(new Error("lost the race"))).toBe(false);
 expect(hostSpaceBirthFailureV1(undefined)).toBe(false);
});
