import{expect,test}from"bun:test";
import{dirname,resolve}from"node:path";
import{fileURLToPath}from"node:url";
import{captureNxAuthorizerSourcesV1,nxAuthorizerCapturedBytesV1,nxAuthorizerInstalledPackagesV1}from"../../🟦️.ts";

const root=resolve(dirname(fileURLToPath(import.meta.url)),"../../../../../../../../../../.."),library="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/";

/** 🧩️ A lazily imported installed validator (`ajv`, reached through the native catalog selection) is an installed tool package of the cold walk, so the closure of the script-input inference captures without refusing its resolved installed path (`Concrete captured workspace path required: .cache/.../node_modules/ajv/...`). */
test("the script-input inference cold walk leaves the installed validator outside the captured closure",async()=>{
 expect(nxAuthorizerInstalledPackagesV1).toContain("ajv");
 const owner=library+"🏗️build/🕸️graph/📥️inference/🧭️script-inputs/🟨️.mjs";
 const source=await captureNxAuthorizerSourcesV1(root,owner,AbortSignal.timeout(400000));
 const paths=[...nxAuthorizerCapturedBytesV1(source).keys()];
 expect(paths).toContain(owner);
 expect(paths.filter(path=>path.split("/").includes("node_modules")||path.startsWith(".cache/"))).toEqual([]);
},420000);
