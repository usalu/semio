import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {makeFixture} from "./ifc-earlier-private-label-fixture.ts";
const proto=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
if(!process.env.IFC_TEXT_BASELINE)(await import("./ifc-earlier-text-shadow.ts")).register();
test("text worker proves the typed occurrence, edits and undoes exact STEP",async()=>{
 const g=globalThis as any,oldPost=g.postMessage,oldOn=g.onmessage,messages:any[]=[];g.postMessage=(value:unknown)=>messages.push(value);
 try{
  await import(resolve(proto,"edition-worker.ts"));
  const send=async(data:any)=>{messages.length=0;await g.onmessage({data});const row=messages.filter(x=>x.kind!=="progress").at(-1);if(!row)throw Error("missing worker reply");return row;};
  for(const edition of ["IFC4","IFC2X3"] as const){
   const source=(await makeFixture(edition)).replace("IFCLABEL('Reference A')","IFCTEXT('Before')"),product=edition==="IFC4"?30n:17n,tuple={product,set:9002n,relation:9003n,property:9001n},blob=new Blob([source]);
   const opened=await send({kind:"open",edition,source:blob,preview:false,replay:[]}),revision=opened.state.revision;
   const proof=await send({kind:"property-scalar-eligibility",revision,requestId:"q",expected:"IFCTEXT",...tuple});expect(proof.kind).toBe("property-scalar-eligibility");expect(proof.value).toEqual({kind:"text",value:"Before"});expect(proof.eligible).toBe(true);
   const edit={kind:"setPrivateScalar",...tuple,value:{kind:"text",value:"Line 1\nO'Brien 😃"}},changed=await send({kind:"edit",revision,edit});expect(changed.kind).toBe("edited");
   let rev=changed.state.revision;const actual=await send({kind:"export",revision:rev});expect(await actual.file.text()).toContain("IFCTEXT('Line 1\\X2\\000A\\X0\\O''Brien \\X4\\0001F603\\X0\\')");
   const undone=await send({kind:"edit",revision:rev,edit:{kind:"undo"}});rev=undone.state.revision;expect(await (await send({kind:"export",revision:rev})).file.text()).toBe(source);
   const redone=await send({kind:"edit",revision:rev,edit:{kind:"redo"}});rev=redone.state.revision;expect(await (await send({kind:"export",revision:rev})).file.text()).toBe(await actual.file.text());
   const boundary=await send({kind:"edit",revision:rev,edit:{...edit,value:{kind:"text",value:"x".repeat(32767)}}});expect(boundary.kind).toBe("edited");
   const boundaryUndo=await send({kind:"edit",revision:boundary.state.revision,edit:{kind:"undo"}});rev=boundaryUndo.state.revision;expect(await (await send({kind:"export",revision:rev})).file.text()).toBe(await actual.file.text());
   for(const value of ["x".repeat(32768),String.fromCharCode(39).repeat(16384),String.fromCharCode(0xd800)])expect((await send({kind:"edit",revision:rev,edit:{...edit,value:{kind:"text",value}}})).kind).toBe("error");
   expect(await (await send({kind:"export",revision:rev})).file.text()).toBe(await actual.file.text());
   const replayed=await send({kind:"open",edition,source:blob,preview:false,replay:[edit]});expect(replayed.kind).toBe("opened");expect(await (await send({kind:"export",revision:replayed.state.revision})).file.text()).toBe(await actual.file.text());
   const replayUndo=await send({kind:"edit",revision:replayed.state.revision,edit:{kind:"undo"}});expect(await (await send({kind:"export",revision:replayUndo.state.revision})).file.text()).toBe(source);
   const lower=source.replace("IFCTEXT('Before')","ifctext('Before')"),lo=await send({kind:"open",edition,source:new Blob([lower]),preview:false,replay:[]});if(lo.kind==="opened"){const lp=await send({kind:"property-scalar-eligibility",revision:lo.state.revision,requestId:"lower",expected:"IFCTEXT",...tuple});expect(lp.kind).toBe("property-scalar-eligibility");const lc=await send({kind:"edit",revision:lo.state.revision,edit});expect(lc.kind).toBe("edited");const lu=await send({kind:"edit",revision:lc.state.revision,edit:{kind:"undo"}});expect(await (await send({kind:"export",revision:lu.state.revision})).file.text()).toBe(lower);}else expect(lo.message).toContain("expected entity keyword");
   for(const c of [{literal:"IFCLABEL('Reference A')",kind:"label",value:"new label"},{literal:"IFCBOOLEAN(.T.)",kind:"boolean",value:false},{literal:"IFCINTEGER(7)",kind:"integer",value:"-42"}] as const){const input=(await makeFixture(edition)).replace("IFCLABEL('Reference A')",c.literal),openedOld=await send({kind:"open",edition,source:new Blob([input]),preview:false,replay:[]});const command=c.kind==="label"?{kind:"setPrivateLabel",...tuple,value:c.value}:{kind:"setPrivateScalar",...tuple,value:{kind:c.kind,value:c.value}};const oldEdit=await send({kind:"edit",revision:openedOld.state.revision,edit:command});expect(oldEdit.kind).toBe("edited");const oldUndo=await send({kind:"edit",revision:oldEdit.state.revision,edit:{kind:"undo"}});expect(await (await send({kind:"export",revision:oldUndo.state.revision})).file.text()).toBe(input);}
   const shared=(await makeFixture(edition,"property-shared")).replace("IFCLABEL('Reference A')","IFCTEXT('Before')"),s=await send({kind:"open",edition,source:new Blob([shared]),preview:false,replay:[]});
   expect((await send({kind:"property-scalar-eligibility",revision:s.state.revision,requestId:"q",expected:"IFCTEXT",...tuple})).kind).toBe("error");
  }
 }finally{g.postMessage=oldPost;g.onmessage=oldOn;}
},30000);
