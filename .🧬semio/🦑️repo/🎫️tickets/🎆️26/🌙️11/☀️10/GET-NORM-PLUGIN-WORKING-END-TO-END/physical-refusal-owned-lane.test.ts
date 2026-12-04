import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";

type Control={signal:AbortSignal;owner:string;valid:boolean};
async function withMockOwnedLane<T>(owner:Control,lane:{root:string;id:string},fresh:boolean,hold:(root:string,id:string)=>boolean,body:(value:{holdForRestart:(writer:Control)=>boolean})=>Promise<T>):Promise<T>{
 let active=true;
 const holdForRestart=(writer:Control):boolean=>{
  if(!active||fresh)return false;
  try{if(!owner.valid||!writer.valid||owner.signal.aborted||writer.signal.aborted||writer.owner!==owner.owner)throw Error("control");return hold(lane.root,lane.id);}catch{return false;}
 };
 try{return await body(Object.freeze({holdForRestart}));}finally{active=false;}
}

test("owner-created hold is exact, controlled, bounded by scope and best effort",async()=>{
 const db=new Database(":memory:");try{db.exec("create table observed(root text,id text)");const lane={root:"/owned",id:"p123"},controller=new AbortController(),owner={signal:controller.signal,owner:"alpha",valid:true},writer={...owner},foreign={...writer,owner:"beta"},invalid={...writer,valid:false};let saved:(control:Control)=>boolean=()=>true;
 const result=await withMockOwnedLane(owner,lane,false,(root,id)=>{db.query("insert into observed values (?,?)").run(root,id);return true;},async cap=>{saved=cap.holdForRestart;expect(cap.holdForRestart(foreign)).toBe(false);expect(cap.holdForRestart(invalid)).toBe(false);expect(cap.holdForRestart(writer)).toBe(true);return "completed";});
 expect(result).toBe("completed");expect(saved(writer)).toBe(false);expect(db.query("select root,id from observed").all()).toEqual([{root:"/owned",id:"p123"}]);
 await withMockOwnedLane(owner,lane,true,()=>{throw Error("fresh should not hold");},async cap=>expect(cap.holdForRestart(writer)).toBe(false));
 await withMockOwnedLane(owner,lane,false,()=>{throw Error("hold failed");},async cap=>expect(cap.holdForRestart(writer)).toBe(false));
 await withMockOwnedLane(owner,lane,false,()=>true,async cap=>{controller.abort(Error("cancel"));expect(cap.holdForRestart(writer)).toBe(false);});
 }finally{db.close();}
});
