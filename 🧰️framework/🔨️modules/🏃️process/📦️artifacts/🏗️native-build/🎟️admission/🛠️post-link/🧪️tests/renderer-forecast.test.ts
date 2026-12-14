import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {postLinkRendererColdBytesV1,POST_LINK_POLICY_V1} from "../🟦️.ts";

test("the bounded renderer cold model matches its independent input-scaled oracle",()=>{
 const db=new Database(":memory:");
 try{
  for(const name of ["wasm-bindgen","wasm-opt"] as const)for(const bytes of [0,142930995,POST_LINK_POLICY_V1.forecastFamilies["renderer-wgpu"].maximumInputBytes]){
   const tool=POST_LINK_POLICY_V1.tools[name],expected=db.query("select ?1*1048576+?2*?3").values(tool.baseMegabytes,tool.megabytesPerInputMegabyte,bytes)[0]![0];
   expect(postLinkRendererColdBytesV1(name,bytes)).toBe(expected);
  }
  expect(()=>postLinkRendererColdBytesV1("wasm-bindgen",POST_LINK_POLICY_V1.forecastFamilies["renderer-wgpu"].maximumInputBytes+1)).toThrow();
 }finally{db.close();}
});
