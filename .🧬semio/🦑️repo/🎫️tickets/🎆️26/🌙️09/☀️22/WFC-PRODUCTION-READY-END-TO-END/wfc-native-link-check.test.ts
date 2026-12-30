import {test,expect} from "bun:test";
import cases from "./wfc-native-link-cases.json" with {type:"json"};
import { checkLinkEvidenceV1 } from "./wfc-native-link-check.ts";
test("refuses failed, unclosed, ambiguous and mismatched observations",()=>{
 for(const c of cases.cases){
  const artifact={path:"/target/wasm32-wasip2/release/semio_hub_wfc_component.wasm",sha256:"a".repeat(64),stagedPath:"/gen/w/key/component.wasm",stagedSha256:c.matching?"a".repeat(64):"b".repeat(64)};
  const receipt={status:c.status,cancelled:c.cancelled,units:Array.from({length:c.selected},()=>({message:{reason:"compiler-artifact",target:{name:"semio_hub_wfc_component",kind:["cdylib"]},filenames:[artifact.path]},artifacts:[artifact]}))};
  const run=()=>checkLinkEvidenceV1(receipt,{closed:c.closed});
  if(c.expected)expect(run().stagedSha256,c.name).toBe("a".repeat(64));else expect(run,c.name).toThrow();
 }
});

test("refuses mismatched manifest, target kind and Cargo filename",()=>{
 const a={path:"/target/wasm32-wasip2/release/semio_hub_wfc_component.wasm",sha256:"a".repeat(64),stagedPath:"/gen/w/key/component.wasm",stagedSha256:"a".repeat(64)};
 const message={reason:"compiler-artifact",manifest_path:"/cut/Cargo.toml",target:{name:"semio_hub_wfc_component",kind:["cdylib"]},filenames:[a.path]};
 const receipt=(m:typeof message)=>({status:0,cancelled:false,units:[{message:m,artifacts:[a]}]});
 expect(()=>checkLinkEvidenceV1(receipt(message),{closed:true},"/other/Cargo.toml")).toThrow();
 expect(()=>checkLinkEvidenceV1(receipt({...message,target:{...message.target,kind:["rlib"]}}),{closed:true})).toThrow();
 expect(()=>checkLinkEvidenceV1(receipt({...message,filenames:[]}),{closed:true})).toThrow();
});
