import {Database} from "bun:sqlite";
import {expect,test} from "bun:test";
import cases from "./custody.json";
import {repositoryCommittedDarwinCompilerLaneV1} from "../⚓️active.ts";

const placement=(root:string)=>({parent:{directory:root+"/parent"},child:{directory:root+"/child"}}) as never;

test.each(cases.cases)("a lane is committed only when its receipts and backings exist: $name",row=>{
 using db=new Database(":memory:");
 const oracle=db.query("SELECT count(DISTINCT value)=5 FROM json_each(?1) WHERE value IN ('parent/image.json','parent/fixed.dmg','child/image.json','child/fixed.dmg','child/substrate-birth.json')").values(JSON.stringify(row.files))[0]![0];
 expect(Boolean(oracle)).toBe(row.committed);
 const files=new Set(row.files.map(file=>"/lane/"+file));
 expect(repositoryCommittedDarwinCompilerLaneV1(placement("/lane"),path=>files.has(path))).toBe(row.committed);
});
