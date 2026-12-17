import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./xlsx-scope.json" with {type:"json"};
import {rootDevPlaygroundRequestV1} from "../📨️playground-request/🟦️.ts";
import {sourceCutPluginsV1,sourceCutResumeArgumentsV1} from "../📸️cut-flag/🟦️.ts";
test("XLSX held scope selects Office and resumes its cut",()=>{const db=new Database(":memory:");try{for(const row of fixture.cases){const request=rootDevPlaygroundRequestV1(["dev","playground","s","react","prototype",row.flag]);const oracle=db.query("select ?1='--source-cut=xlsx' or (substr(?1,1,18)='--source-cut=xlsx@' and length(substr(?1,19))=64 and substr(?1,19) not glob '*[^0-9a-f]*') valid").get(row.flag) as {valid:number};expect(Boolean(request)).toBe(row.valid);expect(Boolean(request)).toBe(Boolean(oracle.valid));if(request)expect(request.sourceCutComponent).toBe("xlsx");}expect(sourceCutPluginsV1("xlsx")).toEqual(["stdio-office"]);expect(sourceCutResumeArgumentsV1(["dev","playground","s","react","prototype","--source-cut=xlsx"],"a".repeat(64))?.at(-1)).toBe("--source-cut=xlsx@"+"a".repeat(64));}finally{db.close();}});
