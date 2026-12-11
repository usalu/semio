import{test,expect}from"bun:test";
import{Database}from"bun:sqlite";
import Ajv from"ajv";
import cases from"./custody.json" with{type:"json"};
import schema from"./custody.schema.json" with{type:"json"};
import{inheritedPartitionValidV1}from"../🟦️.ts";
test("inherited candidate custody",()=>{expect(new Ajv().validate(schema,cases)).toBe(true);const db=new Database(":memory:");for(const row of cases){const actual=inheritedPartitionValidV1(row.token,row.group,row.door,row.digest,row.coverage),oracle=db.query<{value:number},[number,number,number,number,number]>("SELECT (? AND ? AND ? AND ? AND ?) AS value").get(...[row.token,row.group,row.door,row.digest,row.coverage].map(Number) as [number,number,number,number,number])!.value===1;expect(actual).toBe(row.accepted);expect(actual).toBe(oracle);}db.close();});
