/** 🧪️ Contract: a capture that fails on a missing source names the file that required it, never an anonymous row.
 * @see ../../📤️promotion/🟦️.ts */
import {expect,test} from "bun:test";
import {captureFailureRowV1} from "../../📤️promotion/🟦️.ts";

test("a missing required source is blocked under its importer with the request, the edge and the code",()=>{
 const error=Object.assign(new Error("ENOENT: no such file or directory, lstat '/w/a/b'"),{lineage:{request:"a/b/c.ts",origin:{kind:"import",importer:"x/y.ts",specifier:"../a/b/c.ts"},code:"ENOENT"}});
 const row=captureFailureRowV1(error);
 expect(row.path).toBe("x/y.ts");
 expect(row.message.startsWith("ENOENT a/b/c.ts (import ../a/b/c.ts): ")).toBe(true);
 expect(row.message.length).toBeLessThanOrEqual(300);
});
test("an error without a recorded origin keeps the capture row",()=>{
 expect(captureFailureRowV1(new Error("boom"))).toEqual({path:"(capture)",line:0,column:0,message:"boom"});
});
