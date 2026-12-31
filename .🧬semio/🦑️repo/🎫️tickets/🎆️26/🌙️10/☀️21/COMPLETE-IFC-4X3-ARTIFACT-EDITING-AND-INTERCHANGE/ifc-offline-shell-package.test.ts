/** 🔏 Proves the release verifier fences missing or altered offline assets. */
import {expect,test} from "bun:test";
import {readShellTestAssets} from "./ifc-offline-shell-test-assets.ts";
import {resolve} from "node:path";
import {verifyStandaloneIfcAssets} from "./ifc-standalone-split-inventory.ts";

const directory=resolve(process.env.IFC_POC_TEST_DIR!);
const assets=await readShellTestAssets(directory);

test("offline shell inventory requires every source-pinned release byte",()=>{
  expect(()=>verifyStandaloneIfcAssets(assets)).not.toThrow();
  const missing=new Map(assets);
  missing.delete("offline.js");
  expect(()=>verifyStandaloneIfcAssets(missing)).toThrow(/offline/iu);
  const changed=new Map(assets);
  changed.set("app.js",Buffer.concat([assets.get("app.js")!,Buffer.from("\n// altered bytes\n")]));
  expect(()=>verifyStandaloneIfcAssets(changed)).toThrow();
  const alteredManifest=new Map(assets);
  const code=assets.get("offline.js")!.toString("utf8").replace(/"path":"wall[.]ifc"/u,'"path":"forgotten.ifc"');
  expect(code).not.toBe(assets.get("offline.js")!.toString("utf8"));
  alteredManifest.set("offline.js",Buffer.from(code));
  expect(()=>verifyStandaloneIfcAssets(alteredManifest)).toThrow();
});
