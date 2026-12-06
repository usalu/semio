import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import cases from "./capture-membership.json" with {type:"json"};
import {assertFrameworkMembershipV1} from "./capture-membership.mjs";

test("held capture checks selected framework membership without writing",()=>{
 const db=new Database(":memory:");try{for(const law of cases){const calls:string[]=[],owner={manifest:"🧰️framework/Cargo.toml"},port={cargoWorkspaceForManifest:(root:string,manifest:string)=>{calls.push(root+":"+manifest);return owner;},publishSelectedCargoWorkspaceMembershipV1:(root:string,actual:unknown,mode:string,owners:unknown[])=>{expect(actual).toBe(owner);expect(mode).toBe("check");expect(owners).toEqual([owner]);calls.push(root+":"+mode);if(!law.current)throw Error("stale");}};let result=true;try{assertFrameworkMembershipV1(law.root,port)}catch{result=false;}expect(result).toBe(law.current);expect(db.query("select ? = ? as equal").get(result?1:0,law.current?1:0)).toEqual({equal:1});expect(calls).toEqual([law.root+":🧰️framework/Cargo.toml",law.root+":check"]);}}finally{db.close();}
});
