import {readCheckoutTestFilePolicyV1,readTestFileTablesV1,resolveTestFilesV1,routeTestFilesV1,type TestFileRouteV1} from "../../../../../🔬️test-file/🟦️.ts";
import {cargoSourceIdentityV1,type CargoSourceIdentityV1} from "../../../../../🧭️invocation/🗓️schedule/🦀️source/🟦️.ts";
import type {SnapshotReceiptV1} from "../../../../../📸️snapshot/🟦️.ts";

type SelectionV1=Readonly<{root:string;cwd:string;file:string;receipt:SnapshotReceiptV1;manifest:number}>;
type PortsV1=Readonly<{route?:(input:SelectionV1)=>readonly TestFileRouteV1[];identity?:(input:Parameters<typeof cargoSourceIdentityV1>[0])=>CargoSourceIdentityV1}>;

/** 🎯️ Identifies the selected native Cargo route against the caller-held root manifest. */
export function selectedNativeSourceV1(input:SelectionV1,ports:PortsV1={}):CargoSourceIdentityV1{
 const routes=ports.route?ports.route(input):(()=>{const rules=readCheckoutTestFilePolicyV1(input.root),files=resolveTestFilesV1(input.root,input.cwd,[input.file],rules,input.receipt.liveRoot);return routeTestFilesV1(input.root,files,readTestFileTablesV1(input.root,rules),rules);})();
 if(routes.length!==1)throw Error("One native Cargo route required");
 const route=routes[0]!;if(route.file!==input.file||route.mode!=="cargo"||!route.runsOnHost||route.selection?.program!=="repo")throw Error("Exact local Cargo selection required");
 return (ports.identity??cargoSourceIdentityV1)({root:input.root,cwd:input.root,args:route.selection.arguments,receipt:input.receipt,manifest:input.manifest});
}
