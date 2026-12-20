import{test,expect}from"bun:test";
import{Database}from"bun:sqlite";
import{fileURLToPath}from"node:url";
import Ajv from"ajv";
import cases from"./custody.json" with{type:"json"};
import schema from"./custody.schema.json" with{type:"json"};
import{inheritedPartitionValidV1}from"../🟦️.ts";
test("inherited candidate custody",()=>{expect(new Ajv().validate(schema,cases)).toBe(true);const db=new Database(":memory:");for(const row of cases){const actual=inheritedPartitionValidV1(row.token,row.group,row.door,row.digest,row.coverage),oracle=db.query<{value:number},[number,number,number,number,number]>("SELECT (? AND ? AND ? AND ? AND ?) AS value").get(...[row.token,row.group,row.door,row.digest,row.coverage].map(Number) as [number,number,number,number,number])!.value===1;expect(actual).toBe(row.accepted);expect(actual).toBe(oracle);}db.close();});

test("inherited custody is decided before any promotion or drift check",async()=>{const source=await Bun.file(new URL("../🟦️.ts",import.meta.url)).text(),start=source.indexOf("async function startOnceV1"),check=source.indexOf("if(inheritedToken&&!inheritedGroup)",start),verdict=source.indexOf("verdict=storedOnly||inheritedGroup||deferDrift?",start),promotion=source.indexOf("if(!inheritedGroup&&verdict.action===\"promote\"){",start);expect(check).toBeGreaterThan(start);expect(check).toBeLessThan(verdict);expect(verdict).toBeLessThan(promotion);});

import{runSealedDoorV1}from"../🚀️launch/🟦️.ts";
import roots from"./pin-root.json" with{type:"json"};
test("door carries the exact store root of its retained pin",async()=>{const source=await Bun.file(new URL("../🟦️.ts",import.meta.url)).text();expect(source).toContain("...pin&&pinned?{pin,pinned,pinRoot}:{}");const db=new Database(":memory:");try{for(const row of roots){const sql=db.query<{value:string},[string]>("SELECT ? AS value").get(row.pinRoot)!.value;expect(sql).toBe(row.expected);const code=await runSealedDoorV1({launch:["-e",`require("node:fs").writeSync(4,"ready\\n");process.exit(process.env.SEMIO_SEALED_PARTITION_ROOT===${JSON.stringify(row.expected)}?0:3)`],snapshotPath:fileURLToPath(new URL("./pin-root.json",import.meta.url)),root:row.root,pinRoot:row.pinRoot,pin:"token",pinned:"digest",environment:{},readsGraph:false,startReportMilliseconds:1000});expect(code,row.id).toBe(0);}}finally{db.close();}});
