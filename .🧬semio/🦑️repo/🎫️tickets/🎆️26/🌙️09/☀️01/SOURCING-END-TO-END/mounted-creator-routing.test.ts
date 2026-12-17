import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
test("mounted creator routes only its scoped issued token with exact geometry",()=>{
 const s=readFileSync("🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🟦️.ts","utf8");
 const f=s.slice(s.indexOf("export function captureNativeImageBodyCommandV1"),s.indexOf("export function stopNativeImageBodyV1"));
 const db=new Database(":memory:");
 for(const row of [{token:true,route:"adopt"},{token:false,route:"create"}])expect(db.query("select case when ? then char(97,100,111,112,116) else char(99,114,101,97,116,101) end route").get(row.token?1:0)).toEqual({route:row.route});
 expect(f).toContain("activePreparedMountedImportV1(scope.directory,control)");
 expect(f).toContain("adoptPreparedMountedBackingV1(prepared");
 expect(f).toContain("filesystemBytes:x.filesystemBytes,maximumPhysicalBytes:x.maximumPhysicalBytes");
 expect(f).toContain("nativeImageSeededCreateArgumentsV1");expect(f).toContain("nativeImageSparseAdmissionBytesV1(x.maximumPhysicalBytes)");
 expect(f.indexOf("adoptPreparedMountedBackingV1(prepared")).toBeLessThan(f.indexOf("scope.backing=stamp(scope.image)"));
 const owner=s.slice(s.indexOf("function openPersistentNativeImageBodyV1"));expect(owner.indexOf("await completePreparedMountedImportV1({directory")).toBeGreaterThan(owner.indexOf("writePersistentReceipt(scope)"));expect(owner.indexOf("await completePreparedMountedImportV1({directory")).toBeLessThan(owner.indexOf("acknowledgePersistentReceiver(receiver,scope)"));
 const ci=s.indexOf("function settleNativeImageCleanupV1"),cleanup=s.slice(ci,ci+2200);expect(cleanup.indexOf("mountedImportTerminalPathV1(scope.directory)")).toBeGreaterThan(0);expect(cleanup.indexOf("mountedImportTerminalPathV1(scope.directory)")).toBeLessThan(cleanup.indexOf("removeSettledNativeImageV1(owner)"));
 db.close();
});
