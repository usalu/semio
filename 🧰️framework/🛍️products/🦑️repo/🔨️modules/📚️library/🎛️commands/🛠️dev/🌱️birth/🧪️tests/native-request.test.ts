import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import cases from "./native-request.json" with {type:"json"};
import {nativePlaygroundRunArgumentsV1,rootDevPlaygroundRequestV1} from "../📨️playground-request/🟦️.ts";

test("native requests project the authored launch arguments",()=>{
 using db=new Database(":memory:");
 for(const row of cases){
  const request=rootDevPlaygroundRequestV1(row.argv);
  expect(request).not.toBeNull();
  const actual=nativePlaygroundRunArgumentsV1(request!);
  expect(actual).toEqual(row.expected);
  expect((db.query("select json(?1) = json(?2) as matches").get(JSON.stringify(actual),JSON.stringify(row.expected)) as {matches:number}).matches).toBe(1);
 }
});
