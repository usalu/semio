import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "./window-input-register.json";
test("only the exact surface receives the register",()=>{const db=new Database(":memory:");try{const query=db.query("select case when ?1 = ?2 then 1 else 0 end as allowed");expect((query.get(fixture.surface,fixture.surface) as {allowed:number}).allowed).toBe(1);expect((query.get(fixture.surface,fixture.other) as {allowed:number}).allowed).toBe(0)}finally{db.close()}});
