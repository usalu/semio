import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync,mkdtempSync,rmSync} from "node:fs";
import {join} from "node:path";
import {createUnitWaitPublisherV1,readUnitWaitsV1,unitWaitLinesV1} from "../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};
import gate from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🔣️.json" with {type:"json"};

test("component broker publishes and retires typed wait evidence",()=>{
 const source=readFileSync(new URL("./../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts",import.meta.url),"utf8");
 expect(source).toContain("onWaits:createUnitWaitPublisherV1(inputEnvironment)");
 const directory=mkdtempSync(join(process.cwd(),".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️09/PROCEDURAL-3D-END-TO-END/🗑️generated/waits-"));
 try{
  const publish=createUnitWaitPublisherV1({[gate.definitions.Protocol.const.directoryEnvironment]:directory});
  publish(fixture as Parameters<typeof publish>[0]);
  const rows=readUnitWaitsV1(directory,Date.now(),()=>true);
  expect(rows).toHaveLength(1);
  const db=new Database(":memory:");
  try{
   const actual=db.query("select json_extract(?1,'$[0].unit') unit, json_extract(?1,'$[0].reason') reason, json_extract(?1,'$[0].predictedMegabytes') predicted, json_extract(?1,'$[0].budgetMegabytes') budget").get(JSON.stringify(rows[0]!.rows));
   expect(actual).toEqual({unit:"neutral_component",reason:"idle",predicted:2400,budget:1200});
  }finally{db.close();}
  expect(unitWaitLinesV1("en",rows).join(" ")).toContain("2400 MB");
  expect(unitWaitLinesV1("de",rows).join(" ")).toContain("1200 MB");
  publish([]);expect(readUnitWaitsV1(directory,Date.now(),()=>true)).toEqual([]);
 }finally{rmSync(directory,{recursive:true,force:true});}
});
