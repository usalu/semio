/** 🔌️ Pins the wiring of the opening remedy in the patched sources: the one remedy of the dependencies partition is registered by the growth module that the dependencies storage loads, an opening repeats once and only when its capacity refused it before any body began, outside every store frame and never for removal-only openings, and the growth takes the whole image without a charge reservation. */
import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {join} from "node:path";

const read=(...parts:string[])=>readFileSync(join(import.meta.dirname,...parts),"utf8");
const store=read("../../../../💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts"),growth=read("../🟦️.ts"),storage=read("../../💾️storage/🟦️.ts");
const slice=(text:string,from:string,to:string)=>{const start=text.indexOf(from),end=text.indexOf(to,start+from.length);expect(start,from).toBeGreaterThanOrEqual(0);expect(end,to).toBeGreaterThan(start);return text.slice(start,end);};

test("the opening repeats once, only before the body began, outside frames and never removal-only",()=>{
 const open=slice(store," const open=async():Promise<T|undefined>=>{","return parent?enrollConsumer(parent,phaseControl,open):open();");
 expect(open).toContain("parent===undefined");expect(open).toContain("attempt===0");expect(open).toContain("!started");expect(open).toContain('mode!=="removal-only"');
 expect(store.indexOf("began();return repositoryCacheStoreBodyV1(")).toBeGreaterThan(store.indexOf('"nx.store.reservation"'));
 expect(store.match(/overflowRemedies\.get\(/gu)?.length).toBe(1);
});

test("the dependencies partition registers its one remedy through the module its storage loads, and grows without a reservation",()=>{
 expect(growth).toContain('registerRepositoryCacheOverflowRemedyV1("dependencies"');
 expect(storage).toContain('import "../🪴️image-growth/🟦️.ts";');
 expect(growth).toContain("withRepositoryCacheImageExclusiveV1(");expect(growth).not.toContain("QueuedMaintenanceV1(");
 expect(growth).not.toContain('"../💾️storage/🟦️.ts"');
 const exclusive=slice(store,"export async function withRepositoryCacheImageExclusiveV1","/** 🚦️");
 expect(exclusive).not.toContain("repositoryCacheStoreReservationV1");expect(exclusive).toContain("consumerFrames.getStore()");
});
