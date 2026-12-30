import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {resolve} from "node:path";
import cases from "./ifc-opened-field-cases.json";
if(!process.env.IFC_FIELD_BASELINE)(await import("./ifc-opened-field-overlay.ts")).register();
const path=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/👥️two-human/🧩️opened/🔒️adapter/🟦️.ts");
const {openedUiOwnerV1}=await import(path);

function pageFixture(count=1){
 let value="Demo Wall",closed=0,writes=0;
 const locator={first:()=>locator,waitFor:async()=>{},count:async()=>count,fill:async(v:string)=>{writes++;value=v},inputValue:async()=>value};
 const page={locator:()=>locator,close:async()=>{closed++}};
 return {page,read:()=>value,writes:()=>writes,closed:()=>closed};
}

test("bounded owner fill and read agree with neutral SQLite byte law",async()=>{
 const db=new Database(":memory:"),fits=db.query("SELECT length(?1) <= ?2 AS fits");
 for(const row of cases.cases){
  const value=row.text.repeat(row.repeat),oracle=Boolean((fits.get(Buffer.from(value,"utf16le"),cases.maximumUtf16Units*2) as {fits:number}).fits);
  expect(oracle).toBe(row.accepted);
  const f=pageFixture(),owner=openedUiOwnerV1(f.page as any,new AbortController().signal),ui=owner.ui as any;
  expect(typeof ui.fill).toBe("function");expect(typeof ui.readValue).toBe("function");
  if(row.accepted){await ui.fill("input",value);expect(await ui.readValue("input")).toBe(value);expect(f.writes()).toBe(1);}
  else{await expect(ui.fill("input",value)).rejects.toThrow();expect(f.writes()).toBe(0);expect(await ui.readValue("input")).toBe("Demo Wall");}
  await owner.finish();
 }
 db.close();
});

test("duplicate targets, cancellation and closed owner refuse before writing",async()=>{
 const duplicate=pageFixture(2),first=openedUiOwnerV1(duplicate.page as any,new AbortController().signal);
 await expect((first.ui as any).fill("input","x")).rejects.toThrow("exactly one");expect(duplicate.writes()).toBe(0);await first.finish();
 const f=pageFixture(),controller=new AbortController(),owner=openedUiOwnerV1(f.page as any,controller.signal);controller.abort();
 await expect(Promise.resolve().then(()=>(owner.ui as any).fill("input","x"))).rejects.toThrow();expect(f.writes()).toBe(0);await owner.finish();
 const g=pageFixture(),closed=openedUiOwnerV1(g.page as any,new AbortController().signal);await closed.finish();await expect(Promise.resolve().then(()=>(closed.ui as any).fill("input","x"))).rejects.toThrow("closed");expect(g.writes()).toBe(0);
});
