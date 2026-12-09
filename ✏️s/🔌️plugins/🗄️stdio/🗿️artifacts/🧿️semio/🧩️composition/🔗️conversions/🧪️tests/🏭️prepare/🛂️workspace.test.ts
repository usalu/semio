import{expect,test}from"bun:test";
import{requireSemioPreparationWorkspaceV1,semioPreparationOwnerRootV1}from"../../📜️script.ts";

const authority={repositoryRoot:"/work/snapshots/s/run-1",originalRoot:"/work/checkout"};
test("the preparation runs in the checkout the issuer names: the caller's root or the original checkout its snapshot copies",()=>{
 expect(requireSemioPreparationWorkspaceV1({SEMIO_WORKSPACE_ROOT:"/work/checkout"},authority)).toBe("/work/checkout");
 expect(()=>requireSemioPreparationWorkspaceV1({SEMIO_WORKSPACE_ROOT:"/work/snapshots/s/run-1"},authority)).not.toThrow();
 expect(requireSemioPreparationWorkspaceV1({SEMIO_WORKSPACE_ROOT:"/work/snapshots/s/run-1/"},authority)).toBe("/work/snapshots/s/run-1");
});
test("a foreign or absent workspace is refused",()=>{
 expect(()=>requireSemioPreparationWorkspaceV1({SEMIO_WORKSPACE_ROOT:"/elsewhere"},authority)).toThrow("Actual Semio preparation workspace required");
 expect(()=>requireSemioPreparationWorkspaceV1({},authority)).toThrow("Actual Semio preparation workspace required");
});
test("the owner directory is the one below the caller's workspace, wherever the code was loaded from",()=>{
 const package_="🧩️composition/🔗️conversions";
 expect(semioPreparationOwnerRootV1("/work/snapshots/s/run-1","/work/checkout","/work/checkout/p/q/"+package_)).toBe("/work/snapshots/s/run-1/p/q");
 expect(semioPreparationOwnerRootV1("/work/checkout","/work/checkout","/work/checkout/p/q/"+package_)).toBe("/work/checkout/p/q");
 expect(semioPreparationOwnerRootV1("/work/checkout","/work/lane","/work/lane/p/q/"+package_)).toBe("/work/checkout/p/q");
});
