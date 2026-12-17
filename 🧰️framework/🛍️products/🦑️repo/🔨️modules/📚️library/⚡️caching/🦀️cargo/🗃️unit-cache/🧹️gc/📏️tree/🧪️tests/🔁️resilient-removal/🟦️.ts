/** 🧷️ Contract of the resilient tree removal: an `ENOTEMPTY` while a tree goes (a compiler refilled it, a full disk interrupted the walk) is retried and then renamed aside instead of aborting the collection.
 * @see ../../🟦️.ts */
import {expect,test} from "bun:test";
import {removeTreeResilientV1} from "../../🟦️.ts";

const failure=(code:string)=>Object.assign(new Error(code+": directory not empty"),{code});

function ports(failures:number,code="ENOTEMPTY"){
 const calls:string[]=[];let left=failures;
 return{calls,ports:{
  rm:async(path:string)=>{calls.push("rm "+path);if(left>0){left--;throw failure(code);}},
  rename:async(from:string,to:string)=>{calls.push("rename "+from+" -> "+to.replace(/-\d+-\d+$/u,"-x"));},
  sleep:async(milliseconds:number)=>{calls.push("sleep "+milliseconds);}
 }};
}

test("a tree that goes at the first attempt is removed without retries",async()=>{
 const fixture=ports(0);
 await removeTreeResilientV1("/t/s-1",fixture.ports);
 expect(fixture.calls).toEqual(["rm /t/s-1"]);
});

test("ENOTEMPTY is retried with doubling backoff and the removal then succeeds",async()=>{
 const fixture=ports(2);
 await removeTreeResilientV1("/t/s-1",fixture.ports);
 expect(fixture.calls).toEqual(["rm /t/s-1","sleep 50","rm /t/s-1","sleep 100","rm /t/s-1"]);
});

test("a tree that keeps refilling is renamed aside and removed there",async()=>{
 const fixture=ports(4);
 await removeTreeResilientV1("/t/s-1",fixture.ports);
 expect(fixture.calls.filter(call=>call.startsWith("rename"))).toEqual(["rename /t/s-1 -> /t/s-1.removing-x"]);
 expect(fixture.calls.at(-1)).toContain("rm /t/s-1.removing-");
});

test("a tree that cannot even be removed aside is left as a non-session sibling without failing the collection",async()=>{
 const fixture=ports(5);
 await removeTreeResilientV1("/t/s-1",fixture.ports);
 expect(fixture.calls.at(-1)).toContain(".removing-");
});

test("an error that is not a refill race is never swallowed",async()=>{
 const fixture=ports(1,"EACCES");
 await expect(removeTreeResilientV1("/t/s-1",fixture.ports)).rejects.toThrow("EACCES");
});
