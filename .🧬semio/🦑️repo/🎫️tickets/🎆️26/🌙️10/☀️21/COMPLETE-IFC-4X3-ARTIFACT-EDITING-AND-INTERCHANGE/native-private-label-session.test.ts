/** 🧪 Exercises the actual EditionSession class with a deterministic fake worker transport. */
import {afterAll,expect,test} from "bun:test";
import {resolve} from "node:path";
import {registerLabelSessionV1} from "./native-private-label-session-overlay";
const target={product:44n,relation:50n,set:49n,property:47n},control=()=>({signal:new AbortController().signal});
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
const g=globalThis as any,oldWorker=g.Worker,oldDocument=g.document,requests:any[]=[];let current:any,bad=false;
class FakeWorker {
 onmessage:any;onerror:any;onmessageerror:any;terminated=false;revision="r1";canUndo=false;
 constructor(){current=this}
 terminate(){this.terminated=true}
 postMessage(request:any){
  requests.push(request);
  queueMicrotask(()=>{
   if(this.terminated)return;
   let response:any;
   if(request.kind==="open")response={kind:"opened",state:{revision:this.revision,canUndo:false,canRedo:false},...(request.preview?{preview:{entities:[],meshes:[],findings:[],limited:false}}:{})};
   else if(request.kind==="held-label-hold")response={kind:"held-label-held",requestId:request.requestId,revision:request.revision,token:"aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa",...target};
   else if(request.kind==="held-label-recheck")response={kind:"held-label-checked",requestId:bad?"foreign":request.requestId,revision:request.revision,...target,raw:"IFCLABEL('REI30')",type:"IFCLABEL",unit:"absent",value:"REI30"};
   else if(request.kind==="held-label-release")response={kind:"held-label-released",requestId:request.requestId,revision:request.revision};
   else if(request.kind==="held-label-apply"){this.revision="r3";this.canUndo=true;response={kind:"held-label-edited",requestId:request.requestId,change:{kind:"property",id:47n,...target,slot:2,value:request.value},state:{revision:this.revision,canUndo:true,canRedo:false}}}
   else if(request.kind==="edit"){this.revision="r2";this.canUndo=true;response={kind:"edited",change:{kind:"material-name",id:52n,product:44n,relation:51n,material:52n,value:"Changed"},state:{revision:"r2",canUndo:true,canRedo:false}}}
   else response={kind:"error",message:"unexpected"};
   this.onmessage?.({data:response});
  });
 }
}
g.Worker=FakeWorker;g.document={documentElement:{dataset:{ifcWorkerVersion:"0123456789abcdef"}}};
registerLabelSessionV1();
const {EditionSession}=await import(root+"/edition.ts");
afterAll(()=>{g.Worker=oldWorker;g.document=oldDocument});
test("real session records accepted material and held label before returning",async()=>{
 requests.length=0;bad=false;const session=new EditionSession("IFC2X3",new Blob(["source"]));
 await session.open(control());const held=await (session as any).holdPrivateLabelDraftV1(session.revision,target,control());expect(Object.keys(held)).toEqual([]);
 await session.editPrivateMaterialAtRevision(session.revision!,{kind:"setPrivateMaterial",product:44n,relation:51n,material:52n,value:"Changed"},control());
 const checked=await (session as any).recheckPrivateLabelDraftV1(held,session.revision,control());expect(checked.value).toBe("REI30");
 const result=await (session as any).applyPrivateLabelDraftV1(held,checked.revision,"REI60",control());
 expect(result.value).toBe("REI60");expect(session.revision).toBe("r3");expect(session.draftCommands()).toEqual([{kind:"setPrivateMaterial",product:44n,relation:51n,material:52n,value:"Changed"},{kind:"setPrivateLabel",...target,value:"REI60"}]);
 session.close();expect(current.terminated).toBe(true);
});
test("discard sends a correlated release; close invalidates handles without reopening",async()=>{
 const session=new EditionSession("IFC2X3",new Blob(["source"]));await session.open(control());
 const held=await (session as any).holdPrivateLabelDraftV1(session.revision,target,control());await (session as any).discardPrivateLabelDraftV1(held,control());
 expect(requests.at(-1).kind).toBe("held-label-release");await expect((session as any).recheckPrivateLabelDraftV1(held,session.revision,control())).rejects.toThrow();
 const held2=await (session as any).holdPrivateLabelDraftV1(session.revision,target,control());session.close();
 await expect((session as any).recheckPrivateLabelDraftV1(held2,session.revision,control())).rejects.toThrow();expect(current.terminated).toBe(true);
});
test("mismatched reply correlation closes the owning worker and never adds history",async()=>{
 const session=new EditionSession("IFC2X3",new Blob(["source"]));await session.open(control());const held=await (session as any).holdPrivateLabelDraftV1(session.revision,target,control());bad=true;
 await expect((session as any).recheckPrivateLabelDraftV1(held,session.revision,control())).rejects.toThrow();expect(current.terminated).toBe(true);expect(session.draftCommands()).toEqual([]);bad=false;session.close();
});
