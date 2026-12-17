import {expect,test} from "bun:test";
import {DISK_WATERMARK_POLICY_V1} from "../🟦️.ts";
import {measureDiskCollectableV1} from "../🔌️real/🟦️.ts";
import cases from "./🧫️fixtures/🧊️collectable.json";

const policy=DISK_WATERMARK_POLICY_V1;

test("the fingerprint of a worker pass names its areas, changes with a new entry and is unknown where the pass is not limited to areas or a directory cannot be read",()=>{
 const rows:Record<string,{mtimeMs:number;entries:number}|null|undefined>={scratch:{mtimeMs:1,entries:2},"nx-tmp":null,"rust-tmp":{mtimeMs:3,entries:0},"test-sandbox":{mtimeMs:4,entries:1}};
 const ports=(table:typeof rows)=>({directory:(_root:string,id:string)=>id,stat:(directory:string)=>table[directory]});
 const first=measureDiskCollectableV1("/w","hard","worker",policy,ports(rows));
 expect(first).toBe("scratch:1:2|nx-tmp:-|rust-tmp:-|test-sandbox:4:1");
 expect(measureDiskCollectableV1("/w","hard","worker",policy,ports(rows))).toBe(first);
 expect(measureDiskCollectableV1("/w","hard","worker",policy,ports({...rows,scratch:{mtimeMs:1,entries:3}}))).not.toBe(first);
 expect(measureDiskCollectableV1("/w","hard","worker",policy,ports({...rows,scratch:undefined}))).toBeUndefined();
 expect(measureDiskCollectableV1("/w","hard","coordinator",policy,ports(rows))).toBeUndefined();
 expect(measureDiskCollectableV1("/w","soft","coordinator",policy,ports(Object.fromEntries(policy.levels.soft.areas.map(id=>[id,{mtimeMs:5,entries:1}]))))).toBe(policy.levels.soft.areas.map(id=>`${id}:5:1`).join("|"));
});

test("hard reclaim fingerprints stay quiet when a worker rewrites an empty area",()=>{
 const fingerprint=(row:(typeof cases)[number]["before"])=>measureDiskCollectableV1("/w","hard","worker",policy,{
  directory:(_root,id)=>id,
  stat:directory=>directory==="test-sandbox"?row:null,
 });
 for(const vector of cases)expect(fingerprint(vector.before)===fingerprint(vector.after)).toBe(vector.same);
});
