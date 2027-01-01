import { captureCheckoutSnapshotV1 } from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import { machineSharedRootV1 } from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import { createNativeBuildCallerCapabilitiesV1 } from "../../../../../🏗️build/📥️caller/🟦️.ts";
import { withFrozenReleaseSourceLaneV1 } from "../../../../../⚡️caching/📦️artifacts/🏗️native-build/🧊️release-lane/🟦️.ts";

import { test, expect } from "bun:test";
import { mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { createRequire } from "node:module";
import { createIssuedResourceControlV1, createScriptProcessEnvelope, withScriptProcessEnvelope } from "@semio-tech/process/routing";
import { withFrozenBrowserFrontendV1 } from "../🟦️.ts";

test("a real frozen frontend reads its own channel version after the live version changes", async () => {
  const generated = process.env.SEMIO_TEST_ARTIFACT_DIR;
  if (!generated) throw Error("Ticket artifacts required");
  const directory = realpathSync(mkdtempSync(join(generated, "v-")));
  const workspace = join(directory, "w"), prior = process.env.SEMIO_LAND_CACHE;
  process.env.SEMIO_LAND_CACHE = join(directory, "c");
  try {
    const dependency=join(workspace,"packages","channel"), version=join(dependency,"channel.json");
    mkdirSync(join(workspace,"node_modules"),{recursive:true});
    mkdirSync(dependency,{recursive:true});
    writeFileSync(join(workspace, "package.json"), '{"name":"frozen-frontend-fixture","workspaces":["packages/*"]}');
    writeFileSync(join(dependency, "package.json"), '{"name":"frozen-channel-fixture","exports":"./channel.json"}');
    writeFileSync(version, '{"version":29}');
    symlinkSync(dependency,join(workspace,"node_modules","frozen-channel-fixture"),process.platform==="win32"?"junction":"dir");
    const snapshot = await captureCheckoutSnapshotV1({workspace, entries:["package.json","packages"]});
    writeFileSync(version, '{"version":30}');
    const args = ["dev","browser-site","raster","release", "--component-source=" + snapshot.digest];
    const capabilities = createNativeBuildCallerCapabilitiesV1(workspace,args,"semio",{SEMIO_BUILD_MODE:"release"});
    await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:frozen-browser-frontend",maximumElapsedMilliseconds:45000},capabilities,Date.now()), async invocation => {
      const control = createIssuedResourceControlV1(invocation,"test:frozen-browser-frontend",0);
      await withFrozenReleaseSourceLaneV1(workspace,snapshot,invocation,control,lane =>
        withFrozenBrowserFrontendV1(workspace,invocation,control,lane,async (root,environment) => {
          expect(root).not.toBe(workspace);
          const resolveDependency=createRequire(join(root,"package.json")).resolve("frozen-channel-fixture");
          expect(resolveDependency).toBe(join(root,"packages","channel","channel.json"));
          expect(readFileSync(resolveDependency,"utf8")).toBe('{"version":29}');
          expect(readFileSync(version,"utf8")).toBe('{"version":30}');
          expect(machineSharedRootV1(root,[".cache","b","p","m"],environment)).toBe(workspace);
        }));
    });
  } finally {
    if (prior === undefined) delete process.env.SEMIO_LAND_CACHE;
    else process.env.SEMIO_LAND_CACHE = prior;
    rmSync(directory,{recursive:true,force:true});
  }
}, 45000);
