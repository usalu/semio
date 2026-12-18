import {expect,test} from "bun:test";
import {compilerCloseEchoesFailureV1} from "../🟦️.ts";

/** 🪞️ A close failure that repeats the body failure never hides it behind an aggregate; a different close failure still does. */
test("the close of the compiler image echoes the body failure only when it repeats it",()=>{
 const failure=new Error("cargo fetch --locked exited with status 101");
 expect(compilerCloseEchoesFailureV1(failure,failure)).toBe(true);
 expect(compilerCloseEchoesFailureV1(failure,new Error("cargo fetch --locked exited with status 101"))).toBe(true);
 expect(compilerCloseEchoesFailureV1(failure,new Error("wrapped",{cause:failure}))).toBe(true);
 expect(compilerCloseEchoesFailureV1(failure,new AggregateError([failure,new Error("cargo fetch --locked exited with status 101")],"Native borrower accepted work failed after confirmed release"))).toBe(true);
 expect(compilerCloseEchoesFailureV1(failure,new AggregateError([failure,new Error("release refused")],"x"))).toBe(false);
 expect(compilerCloseEchoesFailureV1(failure,new AggregateError([],"x"))).toBe(false);
 expect(compilerCloseEchoesFailureV1(failure,new Error("release refused"))).toBe(false);
 expect(compilerCloseEchoesFailureV1(failure,"text")).toBe(false);
});
