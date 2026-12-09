import {expect,test} from "bun:test";
import {resolve,join} from "node:path";
import {callerMachineRootV1,callerMachineWorkspaceV1,callerOriginalRootV1,callerRepositoryRootV1} from "../../🟦️.ts";

const snapshot=resolve("/tmp/semio-snapshot-lane/source-1"),live=resolve("/tmp/semio-live-root"),foreign=resolve("/tmp/semio-other-root");

/** 🏠️ Machine state belongs to the original checkout of a command snapshot; the sources stay on the snapshot. */
test("the machine root of a snapshot caller is its original checkout and a live caller keeps its own",()=>{
 const caller={workspaceRoot:snapshot,originalRoot:live};
 expect(callerMachineRootV1(caller)).toBe(live);expect(callerRepositoryRootV1(caller)).toBe(snapshot);expect(callerMachineRootV1(caller)).toBe(callerOriginalRootV1(caller));
 expect(callerMachineRootV1({workspaceRoot:live})).toBe(live);
 expect(callerMachineRootV1({workspaceRoot:live,originalRoot:live})).toBe(live);
});

/** 🏠️ Issuers and consumers of machine state agree on one root, whichever admitted root they name. */
test("a snapshot workspace maps to the original checkout, the original and foreign workspaces stay",()=>{
 const caller={workspaceRoot:snapshot,originalRoot:live};
 expect(callerMachineWorkspaceV1(caller,snapshot)).toBe(live);
 expect(callerMachineWorkspaceV1(caller,live)).toBe(live);
 expect(callerMachineWorkspaceV1(caller,join(live,"sub"))).toBe(join(live,"sub"));
 expect(callerMachineWorkspaceV1(caller,foreign)).toBe(foreign);
 expect(callerMachineWorkspaceV1({workspaceRoot:live},live)).toBe(live);
 expect(callerMachineWorkspaceV1({workspaceRoot:live},foreign)).toBe(foreign);
});
