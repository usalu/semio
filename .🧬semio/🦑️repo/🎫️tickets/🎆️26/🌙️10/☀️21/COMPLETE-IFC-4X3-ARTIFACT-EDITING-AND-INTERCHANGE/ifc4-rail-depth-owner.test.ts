import {expect, test} from "bun:test";
import {readFileSync} from "node:fs";
import {planRailDepth} from "./ifc4-rail-depth-owner.ts";
import cases from "./ifc4-rail-depth-owner-cases.json";
const source=readFileSync("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏢️ifc4/🧗️wall-depth/🧗️wall-depth.ifc","utf8");
const control={signal:new AbortController().signal,yieldControl:async()=>{},progress:()=>{}};
test("plan derives all six exact fields without publication",async()=>{
 const plan=await planRailDepth(source,219n,"3.5",control);
 expect(plan.before).toBe(source);expect(plan.fields.map(x=>Number(x.id))).toEqual(cases.fields);
 expect(plan.units).toEqual({length:90n,area:91n,volume:92n});
 expect(plan.axis).toBe(217n);expect(plan.quantityIds).toEqual([625n,626n,627n,628n,629n,630n,631n,632n]);
 expect(plan.quantityValues).toEqual(["8.","0.3","2.8","2.4","22.4","22.4","6.72","6.72"]);
 for(const id of [1n,2n,4n,5n,6n,59n,60n,90n,91n,92n,94n,95n,128n,132n,133n,136n,137n,212n,213n,214n,215n,216n,217n,218n,219n,220n,563n,625n,626n,627n,628n,629n,630n,631n,632n,633n,634n])expect(plan.protectedIds).toContain(id);
 expect(plan.protectedIds).not.toContain(142n);
 expect(plan.fields.map(x=>x.before)).toEqual(cases.before);expect(plan.fields.map(x=>x.after)).toEqual(cases.after);
 expect((await planRailDepth(plan.after,219n,"2.8",control)).after).toBe(source);
});
test("structural admission handles a coherent dimensional variant and unrelated changes",async()=>{
 let variant=source;
 for(const [a,b] of [["#132=IFCCARTESIANPOINT((4.,0.))","#132=IFCCARTESIANPOINT((3.,0.))"],["#137=IFCCARTESIANPOINT((8.,0.))","#137=IFCCARTESIANPOINT((6.,0.))"],["#213=IFCRECTANGLEPROFILEDEF(.AREA.,$,#133,8.,0.3)","#213=IFCRECTANGLEPROFILEDEF(.AREA.,$,#133,6.,0.4)"],["#59=IFCMATERIALLAYER(#8,0.3", "#59=IFCMATERIALLAYER(#8,0.4"],["#220=IFCMATERIALLAYERSETUSAGE(#60,.AXIS2.,.NEGATIVE.,0.15", "#220=IFCMATERIALLAYERSETUSAGE(#60,.AXIS2.,.NEGATIVE.,0.2"],["#625=IFCQUANTITYLENGTH('Length',$,$,8.","#625=IFCQUANTITYLENGTH('Length',$,$,6."],["#626=IFCQUANTITYLENGTH('Width',$,$,0.3","#626=IFCQUANTITYLENGTH('Width',$,$,0.4"],["#629=IFCQUANTITYAREA('GrossSideArea',$,$,22.4","#629=IFCQUANTITYAREA('GrossSideArea',$,$,16.8"],["#630=IFCQUANTITYAREA('NetSideArea',$,$,22.4","#630=IFCQUANTITYAREA('NetSideArea',$,$,16.8"],["'Rail wall'","'Renamed wall'"]]){expect(variant).toContain(a);variant=variant.replace(a,b)}
 const plan=await planRailDepth(variant,219n,cases.dimensionalVariant.depthAfter,control);
 expect(plan.fields.map(f=>f.after)).toEqual(["3.5","3.5","21.0","21.0","8.4","8.4"]);
 const renumbered=source.replace(/#219(?!\d)/g,"#999999");expect((await planRailDepth(renumbered,999999n,"3.5",control)).fields.map(f=>f.id)).toEqual([214n,627n,629n,630n,631n,632n]);
});
test("two private wall graphs can be planned sequentially",async()=>{
 const ids=[213,214,215,216,217,218,219,625,626,627,628,629,630,631,632,633,634],mapped=new Map(ids.map(id=>[id,id+10000]));
 const clone=ids.map(id=>{const match=new RegExp(`^#${id}=.*$`,"m").exec(source);if(!match)throw Error("missing fixture record");return match[0].replace(/#(\d+)/g,(token,n)=>mapped.has(Number(n))?`#${mapped.get(Number(n))}`:token).replace("3BOtLumxzU4q_8k76jarTH","2BOtLumxzU4q_8k76jarTH").replace("1nFxOVHux0kRhO5$YI6HCb","2nFxOVHux0kRhO5$YI6HCb").replace("2KZcN3gRTR6bl7obAdrMfi","1KZcN3gRTR6bl7obAdrMfi")}).join("\n");
 const combined=source.replace("ENDSEC;\nEND-ISO-10303-21;",`${clone}\nENDSEC;\nEND-ISO-10303-21;`);expect(combined).not.toBe(source);
 const first=await planRailDepth(combined,219n,"3.5",control),second=await planRailDepth(first.after,10219n,"4.0",control);
 expect(first.protectedIds).not.toContain(10219n);expect(second.protectedIds).not.toContain(219n);
 expect(second.fields.map(f=>f.id)).toEqual([10214n,10627n,10629n,10630n,10631n,10632n]);
 const finalFirst=await planRailDepth(second.after,219n,"3.5",control);expect(finalFirst.fields.map(f=>f.before)).toEqual(["3.5","3.5","28.0","28.0","8.4","8.4"]);
});
test("STEP slots ignore quoted and commented record imitations",async()=>{
 const fake="#214=IFCEXTRUDEDAREASOLID(#213,#2,#128,2.8); #627=IFCQUANTITYLENGTH('Height',$,$,2.8,$);",quoted=fake.replaceAll("'","''");
 let altered=source.replace("Walls under roofs, on a sloped slab, with sweeps and reveals",quoted);
 altered=altered.replace("\n#214=IFCEXTRUDEDAREASOLID(#213,#2,#128,2.8);",`\n/* ${fake} */\n#000214 = IFCEXTRUDEDAREASOLID ( #213 , #2 , #128 , 2.8 ) ;`);
 altered=altered.replace("\n#627=IFCQUANTITYLENGTH('Height',$,$,2.8,$);","\n#000627 = IFCQUANTITYLENGTH ( 'Height' , $ , $ , 2.8 , $ ) ;");
 const result=await planRailDepth(altered,219n,"3.5",control);
 expect(result.after).toContain(quoted);expect(result.after).toContain(`/* ${fake} */`);
 expect(result.after).toContain("#000214 = IFCEXTRUDEDAREASOLID ( #213 , #2 , #128 , 3.5 ) ;");
 expect(result.after).toContain("#000627 = IFCQUANTITYLENGTH ( 'Height' , $ , $ , 3.5 , $ ) ;");
 let restored=result.after;for(const field of [...result.fields].reverse()){const before=result.fields.filter(x=>x.start<field.start).reduce((n,x)=>n+x.after.length-x.before.length,0);const start=field.start+before;restored=restored.slice(0,start)+field.before+restored.slice(start+field.after.length)}expect(restored).toBe(altered);
});
test("bounded STEP exponents preserve depth and derive exact decimal quantities",async()=>{
 const exponent=await planRailDepth(source,219n,"3.5E0",control);expect(exponent.fields.map(f=>f.after)).toEqual(["3.5E0","3.5E0","28.0","28.0","8.4","8.4"]);
 const next=await planRailDepth(exponent.after,219n,"3.E0",control);expect(next.fields.map(f=>f.after)).toEqual(["3.E0","3.E0","24.0","24.0","7.2","7.2"]);
 const half=await planRailDepth(source,219n,"0.5",control);expect(half.fields.map(f=>f.after)).toEqual(["0.5","0.5","4.0","4.0","1.2","1.2"]);
 const signed=await planRailDepth(source,219n,"+3.0",control);expect(signed.fields[0].after).toBe("+3.0");
 for(const value of [".5","3","1.E-31","1.E31","-1.0"])await expect(planRailDepth(source,219n,value,control)).rejects.toThrow();
});
import {railDepthRefusalPath} from "./ifc4-rail-depth-refusal-fixture.ts";
test("unproved graph and cancellation fail closed",async()=>{
 const process=Bun.spawn(["repo","tools","exec","--light","bun","--",railDepthRefusalPath],{stdout:"pipe",stderr:"pipe"});
 const deadline=setTimeout(()=>process.kill("SIGKILL"),15000);
 try{
  const [exit,output,errors]=await Promise.all([process.exited,new Response(process.stdout).text(),new Response(process.stderr).text()]);
  expect(exit,errors).toBe(0);
  const proof=output.split("\n").find(line=>line.startsWith('{"railDepthRefusal":'));
  expect(JSON.parse(proof??"{}").railDepthRefusal).toEqual({refusals:23,inputsChanged:7,yields:2});
 }finally{clearTimeout(deadline);}
},20000);
