/** 🧲️ Laws: a boot refused by the installed-drift guard is retried instead of remembered, and a transient resolution failure is never taken for an absent package. */
import{expect,test}from"bun:test";
import{sealedCanaryTransientV1}from"../../📤️promotion/🟦️.ts";
import{nxAuthorizerTransientResolutionV1}from"../../../../⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts";

const drift="error: Installed package changed since capture: @semio-tech/process/x.json (@semio-tech/process@absent -> installed). Fix: rerun";

test("the drift refusal of a boot is transient, an ordinary refusal and a success are not",()=>{
 expect(sealedCanaryTransientV1(1,null,drift)).toBe(true);
 expect(sealedCanaryTransientV1(1,null,"Installiertes Paket seit der Erfassung verändert: y (@semio-tech/process@absent -> installed)")).toBe(true);
 expect(sealedCanaryTransientV1(1,"SIGKILL","")).toBe(true);
 expect(sealedCanaryTransientV1(1,null,"SyntaxError: x")).toBe(false);
 expect(sealedCanaryTransientV1(0,null,drift)).toBe(false);
});

test("host pressure codes on an error or its causes are transient, a missing package is not",()=>{
 for(const code of["EMFILE","ENFILE","EAGAIN","EBUSY","EINTR","EIO","ENOMEM","ETIMEDOUT"]){
  expect(nxAuthorizerTransientResolutionV1(Object.assign(Error("x"),{code}))).toBe(true);
  expect(nxAuthorizerTransientResolutionV1(Error("wrapped",{cause:Object.assign(Error("y"),{code})}))).toBe(true);
 }
 expect(nxAuthorizerTransientResolutionV1(Object.assign(Error("x"),{code:"ENOENT"}))).toBe(false);
 expect(nxAuthorizerTransientResolutionV1(Error("Cannot find package"))).toBe(false);
 expect(nxAuthorizerTransientResolutionV1("EMFILE")).toBe(false);
});
