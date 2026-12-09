import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {nxGraphReceivedStoreRootV1} from "../../🟦️.ts";

/** 🏠️ A snapshot lane issues the received Nx graph store for the live machine root its graph consumers pass, whichever admitted root the Nx process names. */
test("received Nx graph store root is the machine root of a snapshot caller",()=>{
 const snapshot=resolve("/tmp/semio-snapshot-lane/source-1"),live=resolve("/tmp/semio-live-root"),caller={workspaceRoot:snapshot,originalRoot:live};
 expect(nxGraphReceivedStoreRootV1(live,caller)).toBe(live);
 expect(nxGraphReceivedStoreRootV1(snapshot,caller)).toBe(live);
 expect(()=>nxGraphReceivedStoreRootV1(resolve("/tmp/semio-other-root"),caller)).toThrow("Original declared Nx workspace required");
 expect(nxGraphReceivedStoreRootV1(live,{workspaceRoot:live})).toBe(live);
});
