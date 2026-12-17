import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import cases from "./projection-partial-cancel.json" with {type:"json"};

test("partial capture cancellation keeps exact authority through paused retirement",()=>{
 const db=new Database(":memory:");
 try {
  const query=db.query("SELECT NOT ?1 AND (?2 OR ?3) AND ?4 AND ?5 AS allowed");
  for(const row of cases) expect(Boolean((query.get(+row.ack,+row.identity,+row.cancel,+row.source,+row.operation) as {allowed:number}).allowed),row.name).toBe(row.allowed);
  const source=readFileSync(new URL("../../../../📄️docs/🦠️envelope/📥️staging/projection-owner.rs",import.meta.url),"utf8");
  const allowed=source.slice(source.indexOf("pub fn projection_capture_cancel_allowed"),source.indexOf("pub fn projection_capture_begin_cancel"));
  expect(allowed).toContain("self.projection.identity.as_ref().is_some_and(|(source, id, _)| *id == operation && source.matches(cx))");
  const close=source.slice(source.indexOf("pub fn projection_capture_close_step"));
  expect(close.indexOf("self.projection.identity = None")).toBeLessThan(close.indexOf("self.projection.cancel = None"));
  expect(close.indexOf("self.projection.identity = None")).toBeLessThan(close.indexOf("self.projection.ack = None"));
  expect(source).toContain("cx.original_source_parent()?.validate_borrowed_context(cx)?");
  expect(source).toContain("token == receipt");
  const app=readFileSync(new URL("../../../../🔌️plugin-app-impl/🦀️.rs",import.meta.url),"utf8");
  const partial=app.slice(app.indexOf("fn cancel_partial_projection_capture"),app.indexOf("fn admit_cancellation_issuer"));
  expect(partial).toContain("projection_capture_terminal_is_empty(){return Ok(true)}");
  expect(partial).toContain("projection_partial_cancel_allowed(operation,receipt,cx)");
  const driver=readFileSync(new URL("../../../../../⚛️reactor/🏃️runtime/🧰️ops/🎞️raw-media/📸️projection.rs",import.meta.url),"utf8");
  const interrupt=driver.slice(driver.indexOf("pub fn interrupt_begin_step"),driver.indexOf("pub fn close_step"));
  expect(interrupt).toContain("self.validate(cx)?");
  expect(interrupt).toContain("app.cancel_partial_projection_capture(self.begin.operation, &receipt, identity, cx)");
  expect(interrupt.indexOf("if !done { return Ok(false); }")).toBeLessThan(interrupt.indexOf("self.pending = None; self.closed = true"));
 } finally {db.close();}
});
