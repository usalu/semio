/** 🚨️ Contract: the last line of a failed planned run names the first failing task and its first error line in both languages, and only without a failure points to the output above.
 * @see ../🟦️.ts */
import{expect,test}from"bun:test";
import{runFailureTextV1}from"../🟦️.ts";

const plan={scoped:{tasks:[1,2,3]},stale:["a:b"]};

test("a failed run names its first failing task and first error line instead of pointing to the output",()=>{
 const failure={kind:"cargo",task:"semio-a",line:"x.rs:1:2: error[E0308]: mismatched types"};
 const english=runFailureTextV1(["run","a:b"],plan,"failed",undefined,"en",failure),german=runFailureTextV1(["run","a:b"],plan,"failed",undefined,"de",failure);
 expect(english).toContain("First failure (rustc) in semio-a: x.rs:1:2: error[E0308]: mismatched types");expect(english).not.toContain("output above");
 expect(german).toContain("Erster Fehler (rustc) in semio-a: x.rs:1:2: error[E0308]: mismatched types");expect(german).not.toContain("Ausgabe darüber");
});

test("a failed run without a recognised failure keeps the pointer to the output",()=>{
 expect(runFailureTextV1(["run","a:b"],plan,"failed",undefined,"en")).toContain("the cause is in the output above");
 expect(runFailureTextV1(["run","a:b"],plan,"failed",undefined,"de")).toContain("die Ursache steht in der Ausgabe darüber");
});
