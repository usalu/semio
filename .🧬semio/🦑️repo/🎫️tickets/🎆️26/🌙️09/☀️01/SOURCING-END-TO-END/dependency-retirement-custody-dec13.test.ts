import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
const root=resolve(import.meta.dir,"../../../../../../..");
test("consumer checks are wired after writer custody and before irreversible work",()=>{
 const fixed=readFileSync(resolve(root,"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧱️fixed/🟦️.ts"),"utf8");
 const start=fixed.indexOf("export async function retireNativeFixedPlatformV1"),end=fixed.indexOf("\n}",start),body=fixed.slice(start,end);
 expect(body.indexOf("acquireQueuedResourceLease")).toBeGreaterThan(0);expect(body.lastIndexOf("requireNativeImageUnlinkedV1(directory)")).toBeGreaterThan(body.indexOf("acquireQueuedResourceLease"));expect(body.lastIndexOf("requireNativeImageUnlinkedV1(directory)")).toBeLessThan(body.indexOf("await platform.detach"));
 const reset=readFileSync(resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/🟦️.ts"),"utf8");
 const section=reset.slice(reset.indexOf("export async function resetInactiveCachePartitionControlV1"));expect(section.indexOf("captureResourceLeaseWriterProofV1")).toBeGreaterThan(0);expect(section.indexOf("requireNativeImageUnlinkedV1(directory)")).toBeGreaterThan(section.indexOf("captureResourceLeaseWriterProofV1"));expect(section.indexOf("requireNativeImageUnlinkedV1(directory)")).toBeLessThan(section.indexOf("intent-publishing"));
 const whole=readFileSync(resolve(root,"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️whole/🟦️.ts"),"utf8"),resume=whole.slice(whole.indexOf("export async function resumeNativeRecomputableRetirementV1"));
 expect(resume.indexOf("requireNativeImageUnlinkedV1(options.directory)")).toBeGreaterThan(resume.indexOf("acquireQueuedResourceLease"));expect(resume.indexOf("consumer inventory unavailable during quarantine")).toBeGreaterThan(resume.indexOf("acquireQueuedResourceLease"));expect(resume.indexOf("consumer inventory unavailable during quarantine")).toBeLessThan(resume.indexOf("continueRetirement"));
});
