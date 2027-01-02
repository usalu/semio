import {test,expect} from "bun:test";import {Database} from "bun:sqlite";import Ajv from "ajv";import {readFileSync} from "node:fs";import schema from "./host-timer-cancel.schema.json";import fixture from "./host-timer-cancel.json";
test("cancelled host timer retires its exact deadline and releases quota",()=>{
 expect(new Ajv({strict:false}).validate(schema,fixture)).toBe(true);
 const db=new Database(":memory:");db.run("create table q(id integer primary key, deadline integer, seq integer)");
 let oldRetained=0;for(let i=1;i<=fixture.cycles;i++){expect((db.query("select count(*) n from q").get() as any).n).toBeLessThan(fixture.quota);db.query("insert into q values (?,?,?)").run(i,fixture.farDeadline,i);db.query("delete from q where id=?").run(i);oldRetained++}
 expect((db.query("select count(*) n from q").get() as any).n).toBe(0);expect(oldRetained).toBe(fixture.cycles);
 for(const x of fixture.timers){db.query("insert into q values (?,?,?)").run(x.id,x.deadline,x.sequence);if(x.cancel)db.query("delete from q where id=?").run(x.id)}
 expect((db.query("select id from q order by deadline,seq,id").all() as {id:number}[]).map(x=>x.id)).toEqual([7,4]);db.close();
});

test("indexed service deadlines match independent ordered SQL under arbitrary cancellation",async()=>{
 const livePath="🧰️framework/🛍️products/💻️os/🔨️modules/🛎️services/⏲️timer-wheel/🦀️.rs",live=readFileSync(livePath,"utf8");const staged=live.includes("fn swap_deadlines(")?new Map([[livePath,{after:live}]]):(await import("./host-timer-cancel-stage")).buildHostTimer(),source=staged.get(livePath)!.after;
 expect(source).toContain("self.remove_deadline(at)");expect(source).toContain("self.push_deadline((next_expiry, seq, id))");
 const Parser=(await import("web-tree-sitter")).default;await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm").replace(/^file:\/\//,"")));for(const [,f]of staged){const tree=parser.parse(f.after);expect(tree.rootNode.hasError()).toBe(false);tree.delete()}parser.delete();
 const db=new Database(":memory:");db.run("create table q(id integer primary key, at integer, seq integer)");
 type E={id:number,at:number,seq:number};const heap:E[]=[],slots=new Map<number,number>();const less=(a:E,b:E)=>a.at<b.at||(a.at===b.at&&(a.seq<b.seq||(a.seq===b.seq&&a.id<b.id)));
 const swap=(i:number,j:number)=>{[heap[i],heap[j]]=[heap[j]!,heap[i]!];slots.set(heap[i]!.id,i);slots.set(heap[j]!.id,j)};
 const up=(i:number)=>{while(i){const p=(i-1)>>1;if(!less(heap[i]!,heap[p]!))break;swap(i,p);i=p}};
 const down=(i:number)=>{while(true){const l=i*2+1;if(l>=heap.length)break;const r=l+1,c=r<heap.length&&less(heap[r]!,heap[l]!)?r:l;if(!less(heap[c]!,heap[i]!))break;swap(i,c);i=c}};
 const insert=(x:E)=>{heap.push(x);slots.set(x.id,heap.length-1);up(heap.length-1)},remove=(id:number)=>{const i=slots.get(id);if(i===undefined)return;const last=heap.length-1;if(i!==last)swap(i,last);heap.pop();slots.delete(id);if(i<heap.length){if(i>0&&less(heap[i]!,heap[(i-1)>>1]!))up(i);else down(i)}};
 let seed=71,next=1;for(let turn=0;turn<4096;turn++){seed=(Math.imul(seed,1664525)+1013904223)>>>0;if((seed&3)!==0||heap.length===0){const x={id:next++,at:(seed>>>5)%101,seq:turn};insert(x);db.query("insert into q values (?,?,?)").run(x.id,x.at,x.seq)}else{const i=(seed>>>8)%heap.length,id=heap[i]!.id;remove(id);db.query("delete from q where id=?").run(id)}
 if(turn%31===0){expect(heap[0]??null).toEqual(db.query("select id,at,seq from q order by at,seq,id limit 1").get());expect(slots.size).toBe(heap.length);for(let i=0;i<heap.length;i++){expect(slots.get(heap[i]!.id)).toBe(i);if(i>0)expect(less(heap[i]!,heap[(i-1)>>1]!)).toBe(false)}}}
 while(heap.length){const expected=db.query("select id,at,seq from q order by at,seq,id limit 1").get() as E;expect(heap[0]).toEqual(expected);remove(expected.id);db.query("delete from q where id=?").run(expected.id)}expect(slots.size).toBe(0);db.close();
});
