import {expect,test} from "bun:test";
import {landTestRowsV1} from "../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json" with {type:"json"};

for(const row of fixture.cases)test(`a test run on a host without a pinned tool is not verified, never failed: ${row.name}`,()=>{
 const file=row.name+".test.ts",found=landTestRowsV1({files:[{file,status:row.status,tail:row.tail}]});
 expect(found.notVerified).toEqual(row.missing===null?[]:[{file,missing:row.missing}]);
 expect(found.failures.map(failure=>failure.file)).toEqual(row.missing===null&&row.status!=="passed"?[file]:[]);
});
