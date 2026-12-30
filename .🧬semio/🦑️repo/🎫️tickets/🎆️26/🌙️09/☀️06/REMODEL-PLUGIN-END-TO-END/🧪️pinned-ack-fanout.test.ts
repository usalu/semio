import { expect, test } from "bun:test";
test("candidate terminal fanout demands the exact submitted ACK", async () => {
 const source = await Bun.file(new URL("./pinned-terminal-overlay-candidate.ts", import.meta.url)).text();
 const startMarker = "typed = once(typed!,marker,marker+`", endMarker = "`);";
 const start = source.indexOf(startMarker) + startMarker.length, end = source.indexOf(endMarker, start);
 expect(start).toBeGreaterThan(startMarker.length - 1); expect(end).toBeGreaterThan(start);
 const extract = (name:string) => {const mark=`const ${name} = ` + String.fromCharCode(96); const from=source.indexOf(mark)+mark.length, to=source.indexOf(String.fromCharCode(96)+";",from); if(from<mark.length||to<from) throw Error("missing comparator"); return source.slice(from,to);};
 const original=source.slice(start,end), old=extract("oldComparator"), replacement=extract("safeComparator");
 if(!original.includes(old)) throw Error("candidate comparator anchor changed");
 const block=original.replace(old,replacement).replaceAll("export function ", "function ");
 const js = new Bun.Transpiler({loader:"ts"}).transformSync(block);
 class Observers { listeners = new Set<(v: unknown)=>void>(); get size(){return this.listeners.size;} subscribe(cb:(v:unknown)=>void){this.listeners.add(cb);return () => this.listeners.delete(cb);} publish(v:unknown){for(const cb of this.listeners)cb(v);} }
 const factory = new Function("OperationDiagnosticObservers","typedOperationResult","TYPED_OPERATION_LANE_TERMINAL","TYPED_OPERATION_LANE_FAULT",js + "\nreturn { subscribeAcknowledgedImportTerminal, publishAcknowledgedImportTerminals };");
 const api = factory(Observers,(effect: unknown) => effect,10,11);
 const token = {receiver:1,operation:64n,generation:1n,sequence:3,attempt:1};
 const ack = {kind:"message",payload:{source:{tag:"shell",val:1},payload:[1,2,3]}};
 const page = {token,lane:10,acknowledgement:ack}; const events: unknown[]=[];
 const off=api.subscribeAcknowledgedImportTerminal(1,(event:unknown)=>events.push(event));
 api.publishAcknowledgedImportTerminals([{effects:[page]}],[]); expect(events).toHaveLength(0);
 api.publishAcknowledgedImportTerminals([{effects:[page]}],[{...ack,payload:{...ack.payload,payload:[1,2,4]}}]); expect(events).toHaveLength(0);
 api.publishAcknowledgedImportTerminals([{effects:[page]}],[ack,{kind:"patch-ack",payload:{revision:1n}}]); expect(events).toEqual([{token,lane:"terminal"}]);
 off(); api.publishAcknowledgedImportTerminals([{effects:[page]}],[ack]); expect(events).toHaveLength(1);
});
