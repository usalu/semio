import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdirSync,mkdtempSync,readdirSync,rmSync,writeFileSync} from "node:fs";
import {basename,join,resolve} from "node:path";
import {requirePersistentFundedRetirementSettledV1} from "./🟦️.ts";
import schema from "./🔣️schema.json" with {type:"json"};
import cases from "./settled.json" with {type:"json"};

test.each(cases)("$name",row=>{
 const root=mkdtempSync(join(resolve(process.env.SEMIO_TEST_ARTIFACT_DIR!),"fr-"));
 const directory=join(root,"child"),{recordSuffix,pendingSuffix,quarantineSuffix}=schema.definitions.Protocol.const;
 const markers={recordSuffix,pendingSuffix,quarantineSuffix};
 try{
  mkdirSync(directory);
  if(row.marker){
   const marker=directory+markers[row.marker as keyof typeof markers];
   if(row.marker==="quarantineSuffix")mkdirSync(marker);
   else writeFileSync(marker,"{}");
  }
  using db=new Database(":memory:");
  const names=Object.values(markers).map(suffix=>basename(directory)+suffix);
  const oracle=db.query("select exists(select value from json_each(?1) intersect select value from json_each(?2)) as refuses").get(JSON.stringify(readdirSync(root)),JSON.stringify(names)) as {refuses:number};
  expect(Boolean(oracle.refuses)).toBe(row.refuses);
  const check=()=>requirePersistentFundedRetirementSettledV1(directory);
  if(row.refuses)expect(check).toThrow("Funded child retirement continuation required");
  else expect(check).not.toThrow();
 }finally{rmSync(root,{recursive:true,force:true});}
});
