import {expect,test} from "bun:test";
import cases from "./present-file.json" with {type:"json"};
import {selectPresentArchiveV1} from "./🟦️.ts";

for(const row of cases)test(row.name,()=>{
 const live=row.live===null?undefined:new TextEncoder().encode(row.live);
 let stored=0;
 const file=()=>{const chosen=selectPresentArchiveV1(live,row.required);if(chosen===undefined)stored++;return chosen;};
 if(row.expect==="refuse"){expect(file).toThrow();expect(stored).toBe(0);}
 else if(row.expect==="stored"){expect(file()).toBeUndefined();expect(stored).toBe(1);}
 else {expect(file()).toBe(live);expect(stored).toBe(0);}
});
