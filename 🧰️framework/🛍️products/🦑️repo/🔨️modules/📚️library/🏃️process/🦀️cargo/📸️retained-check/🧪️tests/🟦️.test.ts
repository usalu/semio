import {expect,test} from "bun:test";
import {join,resolve} from "node:path";
import {tmpdir} from "node:os";
import {readRetainedCargoCheckRequestV1,retainedCargoCheckSelectionV1} from "../🟦️.ts";
import fixtures from "./🔣️.json" with {type:"json"};

test("the held cut selects one immutable Cargo library and binary check",()=>{
 const base=resolve(tmpdir(),"retained-check-fixture"),root=join(base,"cut"),other=join(base,"other"),digest="1".repeat(64);
 for(const row of fixtures){
  const claim={version:1,root:row.root??root,digest,manifest:row.manifest??"nested/Cargo.toml",...row.extra?{skipLock:true}:{}};
  const held={root:row.heldRoot?other:root,digest:row.heldDigest?.repeat(64)??digest};
  const physical=join(row.physical?other:root,claim.manifest);
  const select=()=>retainedCargoCheckSelectionV1(readRetainedCargoCheckRequestV1(claim),held,physical);
  if(row.accepted)expect(select(),row.id).toEqual({cwd:root,manifest:physical,arguments:["check","--locked","--lib","--bins","--manifest-path",physical]});
  else expect(select,row.id).toThrow();
 }
});
