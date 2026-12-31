/** 🧱 Verifies exact wall proof refusals outside the shared test runtime. */
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {planRailDepth} from "./ifc4-rail-depth-owner.ts";
import authored from "./IFC4-RAIL-DEPTH-CASE.json";

export const railDepthRefusalPath=import.meta.path;

if(import.meta.main){
 const source=readFileSync(authored.fixture,"utf8");
 const control={signal:new AbortController().signal,yieldControl:async()=>{},progress:()=>{}};
 let refusals=0,inputsChanged=0;
 const refuses=async(value:Promise<unknown>)=>{await assert.rejects(value);refusals++;};
 for(const changed of [source.replace("#213=IFCRECTANGLEPROFILEDEF(.AREA.,$,#133,8.,0.3)", "#213=IFCRECTANGLEPROFILEDEF(.AREA.,$,#133,8.,0.4)"),source.replace(".SQUARE_METRE.",".METRE."),source.replace("#634=IFCRELDEFINESBYPROPERTIES", "#634=IFCRELVOIDSELEMENT"),source.replace("(#219),#633", "(#219,#220),#633"),source.replace("#213,#2,#128,2.8", "#213,#2,#128,2.9"),source.replace("#214));", "#214,#214));"),source.replace("#220=IFCMATERIALLAYERSETUSAGE", "#220=IFCMATERIAL")]){
  assert.notEqual(changed,source); inputsChanged++;await refuses(planRailDepth(changed,219n,"3.5",control));
 }
 await refuses(planRailDepth(source,219n,"3.5",{...control,signal:AbortSignal.abort()}));
 await refuses(planRailDepth(source,218n,"3.5",control));
 for(const ref of [214,213,216,218,627,633]){
  const changed=source.replace("#634=IFCRELDEFINESBYPROPERTIES",`#999999=IFCPRODUCTDEFINITIONSHAPE($,$,(#${ref}));\n#634=IFCRELDEFINESBYPROPERTIES`);
  await refuses(planRailDepth(changed,219n,"3.5",control));
 }
 await refuses(planRailDepth(source.replace("#59=IFCMATERIALLAYER(#8,0.3", "#59=IFCMATERIALLAYER(#8,0.30000000000000001"),219n,"3.5",control));
 await refuses(planRailDepth(source.replace("#128=IFCDIRECTION((0.,0.,1.))", "#128=IFCDIRECTION((1.E-999,0.,1.))"),219n,"3.5",control));
 for(const value of ["0.","-1.0","1e3","1.000000000001","999999999999999.0"])await refuses(planRailDepth(source,219n,value,control));
 const abort=new AbortController();let yields=0;
 await refuses(planRailDepth(source,219n,"3.5",{...control,signal:abort.signal,yieldControl:async()=>{if(++yields===2)abort.abort()}}));
 assert.equal(yields,2);
 console.log(JSON.stringify({railDepthRefusal:{refusals,inputsChanged,yields}}));
}
