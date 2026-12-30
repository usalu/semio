import {expect,test} from "bun:test";
const shadow = process.env.IFC_PROPERTY_BASELINE ? await import("./ifc-edition-session-epoch-shadow.ts") : await import("./ifc-earlier-property-session-shadow.ts");
shadow.register();
const {EditionSession}=await import(shadow.path);
class FakeWorker {
 static all:FakeWorker[]=[];
 onmessage:((event:{data:any})=>void)|null=null;
 onerror:((event:any)=>void)|null=null;
 onmessageerror:(()=>void)|null=null;
 sent:any[]=[]; terminated=false;
 constructor(){FakeWorker.all.push(this);}
 postMessage(message:any){this.sent.push(message);}
 terminate(){this.terminated=true;}
 reply(data:any){this.onmessage?.({data});}
}
Object.defineProperty(globalThis,"Worker",{value:FakeWorker,configurable:true,writable:true});
const tick=async()=>{for(let i=0;i<12;i++)await Promise.resolve();};
const opened=(revision="0")=>({kind:"opened",preview:{entities:[],meshes:[],findings:[],limited:false},state:{revision,canUndo:false,canRedo:false}});
const fresh=()=>new EditionSession("IFC4",new Blob(["fixture"]));
async function connect(s:any){const p=s.open({});await tick();const w=FakeWorker.all.at(-1)!;w.reply(opened());await p;return w;}
test("query waits for edit acknowledgement and captures the resulting revision",async()=>{
 const s=fresh(),w=await connect(s);
 const edit=s.edit({kind:"set",id:1n,value:"one"},{});await tick();
 const query=s.readProperties(30n,"selection-A",{});
 await tick();expect(w.sent.length).toBe(2);expect(w.sent.at(-1).kind).toBe("edit");
 w.reply({kind:"edited",change:{id:1n,value:"one"},state:{revision:"1",canUndo:true,canRedo:false}});
 await edit;await tick();expect(w.sent.at(-1)).toEqual({kind:"properties",revision:"1",product:30n,requestId:"selection-A"});
 w.reply({kind:"properties",revision:"1",product:30n,requestId:"selection-A",rows:[],truncated:false});
 expect((await query).revision).toBe("1");expect(s.draftCommands()).toHaveLength(1);s.close();
});
test("abort retires current worker and later query resumes in order",async()=>{
 const s=fresh(),w=await connect(s),abort=new AbortController();let progress=0;
 const a=s.readProperties(30n,"A1",{signal:abort.signal,progress:()=>progress++}).catch((e:unknown)=>e);await tick();
 const stale=w.onmessage!;stale({data:{kind:"progress",phase:"properties",completed:1,total:10}});expect(progress).toBe(1);
 abort.abort(new Error("cancel"));const b=s.readProperties(17n,"B",{});await a;await tick();
 const next=FakeWorker.all.at(-1)!;expect(w.terminated).toBe(true);expect(next).not.toBe(w);
 stale({data:{kind:"progress",phase:"properties",completed:2,total:10}});expect(progress).toBe(1);
 next.reply(opened());await tick();expect(next.sent.at(-1).requestId).toBe("B");
 next.reply({kind:"properties",revision:"0",product:17n,requestId:"B",rows:[],truncated:false});expect((await b).product).toBe(17n);s.close();
});
test("wrong query identity or revision rejects",async()=>{
 const s=fresh(),w=await connect(s),q=s.readProperties(30n,"A2",{});await tick();
 w.reply({kind:"properties",revision:"old",product:30n,requestId:"A2",rows:[],truncated:false});
 await expect(q).rejects.toThrow("IFC property response changed");s.close();
});
