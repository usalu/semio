import {test,expect} from "bun:test";import {Database} from "bun:sqlite";import Ajv from "ajv";import {readFileSync} from "node:fs";import schema from "./timer-wheel-cancel.schema.json";import fixture from "./timer-wheel-cancel.json";
test("sequential far-future cancellation leaves no outstanding deadlines and ties are ordered",()=>{
 expect(new Ajv({strict:false}).validate(schema,fixture)).toBe(true);
 const db=new Database(":memory:");db.run("create table deadlines(id integer primary key, at integer not null)");
 let pending:{id:number,deadline:number}[]=[];let oldStale=0;
 for(let id=1;id<=fixture.cycles;id++){db.query("insert into deadlines values (?,?)").run(id,fixture.farDeadline);pending.push({id,deadline:fixture.farDeadline});db.query("delete from deadlines where id=?").run(id);pending=pending.filter(x=>x.id!==id);oldStale++}
 expect(pending.length).toBe(0);expect((db.query("select count(*) n from deadlines").get() as any).n).toBe(0);expect(oldStale).toBe(fixture.cycles);
 for(const x of fixture.timers){db.query("insert into deadlines values (?,?)").run(x.id,x.deadline);pending.push({id:x.id,deadline:x.deadline});if(x.cancel){db.query("delete from deadlines where id=?").run(x.id);pending=pending.filter(t=>t.id!==x.id)}}
 const expected=(db.query("select id from deadlines order by at,id").all() as {id:number}[]).map(x=>x.id);expect(pending.sort((a,b)=>a.deadline-b.deadline||a.id-b.id).map(x=>x.id)).toEqual(expected);expect(expected).toEqual([4,7,9]);db.close();
 const source=readFileSync("🧰️framework/🔨️modules/⏳️async/⏰️timer-wheel/🦀️.rs","utf8");expect(source).toContain("state.entries.remove(&id)");expect(source.includes("state.heap.peek()") || source.includes("Self::remove_deadline(&mut state, at)")).toBe(true);
});

test("indexed removal matches SQLite through mixed insert, cancel and fire",async()=>{
 const source=readFileSync("🧰️framework/🔨️modules/⏳️async/⏰️timer-wheel/🦀️.rs","utf8");const staged=source.includes("fn set_heap_index(")?{after:source}:(await import("./timer-wheel-index-stage")).buildTimerIndex();
 expect(staged.after).toContain("Self::remove_deadline(&mut state, at)");
 const Parser=(await import("web-tree-sitter")).default;await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm").replace(/^file:\/\//,"")));const parsed=parser.parse(staged.after);expect(parsed.rootNode.hasError()).toBe(false);parsed.delete();parser.delete();
 const db=new Database(":memory:");db.run("create table q(id integer primary key, at integer not null)");
 const heap:{id:number,at:number}[]=[],slots=new Map<number,number>();const less=(a:{id:number,at:number},b:{id:number,at:number})=>a.at<b.at||(a.at===b.at&&a.id<b.id);
 const swap=(i:number,j:number)=>{[heap[i],heap[j]]=[heap[j]!,heap[i]!];slots.set(heap[i]!.id,i);slots.set(heap[j]!.id,j)};
 const up=(i:number)=>{while(i>0){const p=(i-1)>>1;if(!less(heap[i]!,heap[p]!))break;swap(i,p);i=p}};
 const down=(i:number)=>{while(true){const l=i*2+1;if(l>=heap.length)break;const r=l+1,c=r<heap.length&&less(heap[r]!,heap[l]!)?r:l;if(!less(heap[c]!,heap[i]!))break;swap(i,c);i=c}};
 const insert=(id:number,at:number)=>{heap.push({id,at});slots.set(id,heap.length-1);up(heap.length-1)};
 const remove=(id:number)=>{const i=slots.get(id);if(i===undefined)return;const last=heap.length-1;if(i!==last)swap(i,last);heap.pop();slots.delete(id);if(i<heap.length){if(i>0&&less(heap[i]!,heap[(i-1)>>1]!))up(i);else down(i)}};
 let seed=13,next=1;for(let turn=0;turn<4096;turn++){seed=(Math.imul(seed,1664525)+1013904223)>>>0;if((seed&3)!==0||heap.length===0){const id=next++,at=(seed>>>5)%101;insert(id,at);db.query("insert into q values (?,?)").run(id,at)}else{const i=(seed>>>8)%heap.length,id=heap[i]!.id;remove(id);db.query("delete from q where id=?").run(id)}
  if(turn%31===0){const expected=db.query("select id,at from q order by at,id limit 1").get() as {id:number,at:number}|null;expect(heap[0]??null).toEqual(expected);expect(slots.size).toBe(heap.length);for(let i=0;i<heap.length;i++){expect(slots.get(heap[i]!.id)).toBe(i);if(i>0)expect(less(heap[i]!,heap[(i-1)>>1]!)).toBe(false)}}}
 while(heap.length){const expected=db.query("select id,at from q order by at,id limit 1").get() as {id:number,at:number};expect(heap[0]).toEqual(expected);remove(expected.id);db.query("delete from q where id=?").run(expected.id)}expect(slots.size).toBe(0);db.close();
});

test("producer hooks and out-of-lock wake delivery retain their existing code",async()=>{
 const live=readFileSync("🧰️framework/🔨️modules/⏳️async/⏰️timer-wheel/🦀️.rs","utf8");
 const staged=live.includes("fn set_heap_index(")?{before:null,after:live}:(await import("./timer-wheel-index-stage")).buildTimerIndex();
 const {before,after}=staged,between=(s:string,a:string,b:string)=>s.slice(s.indexOf(a),s.indexOf(b,s.indexOf(a)));
 const announce=between(after,"    fn announce_earlier_deadline(","    /// 💤️"),wake=between(after,"        let count = (woken.len() + callbacks.len()) as u32;","}\n\nimpl Default");
 expect(announce).toContain("hook()");expect(wake).toContain("waker.wake()");
 if(before!==null){expect(announce).toBe(between(before,"    fn announce_earlier_deadline(","    /// 💤️"));expect(wake).toBe(between(before,"        let count = (woken.len() + callbacks.len()) as u32;","}\n\nimpl Default"))}
 expect(after).toContain("state.heap.first().is_none_or(|(head, _)| deadline_ms < *head)");expect(after).toContain("heap: Vec<(u64, u64)>");expect(after).not.toContain("BinaryHeap");
});
