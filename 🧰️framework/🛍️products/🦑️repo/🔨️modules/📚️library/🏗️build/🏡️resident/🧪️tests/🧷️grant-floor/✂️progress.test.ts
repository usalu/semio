import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {sliceCutProgressV1} from "../../🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs";
import {renderBothV1} from "../../📨️protocol/🎚️policy/🟨️.mjs";

test("cut progress reports only observed capacity",()=>{
 const db=new Database(":memory:");
 try{for(const row of [{current:undefined,limit:undefined,key:"cut-unmeasured"},{current:1200,limit:900,key:"cut-grant"},{current:0,limit:0,key:"cut-unmeasured"}]){
  const expected=db.query("select case when ?1 > 0 and ?2 > 0 then 'cut-grant' else 'cut-unmeasured' end as key").get(row.current??0,row.limit??0) as {key:string};
  const decision=sliceCutProgressV1({currentMegabytes:row.current,limitMegabytes:row.limit},2,6);expect(decision.key).toBe(expected.key);expect(decision.key).toBe(row.key);
  const text=renderBothV1("host-slice-owners-"+decision.key,{seconds:1,...decision})!;expect(text.en).not.toContain("  MB");if(decision.key==="cut-unmeasured")expect(text.en).not.toContain("0 MB");expect(text.de).toBeTruthy();
 }const offered=sliceCutProgressV1({offeredMegabytes:800,neededMegabytes:1600},2,6);expect(offered).toEqual({key:"cut-offered",used:2,budget:6,kind:"1600",limit:800});const text=renderBothV1("host-slice-owners-cut-offered",{seconds:1,...offered})!;expect(text.en).toContain("offered 800 MB");expect(text.de).toContain("800 MB an");}finally{db.close();}
});
