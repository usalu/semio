import {test,expect} from "bun:test";
import fixture from "./🔣️.json";
import {createTestFileCargoCountStreamV1} from "../../🟦️.ts";

test("streamed Cargo counts survive large interleaved diagnostics",()=>{
 const stream=createTestFileCargoCountStreamV1(),text=fixture.records[0]+"\n"+"x".repeat(fixture.fillerLength)+"\n"+fixture.records[1]+"\n";
 for(let at=0;at<text.length;at+=113)stream.write(text.slice(at,at+113));
 const rows=[...text.matchAll(/^test result: \w+\. (\d+) passed; (\d+) failed;/gm)];
 expect(stream.counts()).toEqual({pass:rows.reduce((n,r)=>n+Number(r[1]),0),fail:rows.reduce((n,r)=>n+Number(r[2]),0)});
 expect(stream.counts()).toEqual({pass:fixture.pass,fail:fixture.fail});
});
