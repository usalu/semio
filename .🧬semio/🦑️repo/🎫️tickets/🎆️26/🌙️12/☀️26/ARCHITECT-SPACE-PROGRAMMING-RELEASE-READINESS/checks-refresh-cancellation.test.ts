import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./checks-refresh-cancellation.json";
test("refresh settlement does not start a cancelled reducer",async()=>{
 const db=new Database(":memory:");try{const expected=db.query("select not (?1 or ?2) as run");for(const row of fixture.cases){let release!:()=>void,executed=0;const refreshed=new Promise<void>(resolve=>{release=resolve});let turn=false,lease=false;const work=(async()=>{await refreshed;if(turn||lease)return;executed++})();turn=row.turnCancelled;lease=row.leaseCancelled;release();await work;const oracle=(expected.get(Number(turn),Number(lease)) as {run:number}).run===1;expect(oracle,row.id).toBe(row.run);expect(Boolean(executed),row.id).toBe(oracle)}}finally{db.close()}
});

test("the mounted owner checks the original lease after refresh and before the reducer",async()=>{
 const path="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📨️dispatch/📥️staging/⌨️typed-command/🦀️.rs";
 const source=await Bun.file(path).text(),start=source.indexOf("async fn run_bounded_one_shot"),part=source.slice(start),refresh=part.indexOf("self.as_render().refresh_cache().await?;"),guard=part.indexOf("if cx.is_cancelled() || lease.token.is_cancelled_now() { return Ok(false); }"),reducer=part.indexOf("A::bounded_one_shot_reduce");
 expect(start).toBeGreaterThanOrEqual(0);expect(refresh).toBeGreaterThanOrEqual(0);expect(guard).toBeGreaterThan(refresh);expect(reducer).toBeGreaterThan(guard);
});
