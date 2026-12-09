import {readCheckoutTestFilePolicyV1,readTestFileTablesV1,resolveTestFilesV1,routeTestFilesV1,type TestFileRouteV1} from "../../../../../🔬️test-file/🟦️.ts";
import {cargoSourceIdentityV1,cargoSourceObservedIdentityV1,type CargoSourceIdentityV1} from "../../../../../🧭️invocation/🗓️schedule/🦀️source/🟦️.ts";
import type {SnapshotReceiptV1} from "../../../../../📸️snapshot/🟦️.ts";
import { refuseBuildV1 } from "../../../../../📖️texts/🟦️.ts";

type SelectionV1=Readonly<{root:string;cwd:string;file:string;receipt:SnapshotReceiptV1;manifest:number}>;
type PortsV1=Readonly<{route?:(input:SelectionV1)=>readonly TestFileRouteV1[];identity?:(input:Parameters<typeof cargoSourceIdentityV1>[0])=>CargoSourceIdentityV1}>;

function selection(input:SelectionV1,route?:PortsV1["route"]){
 const routes=route?route(input):(()=>{const rules=readCheckoutTestFilePolicyV1(input.root),files=resolveTestFilesV1(input.root,input.cwd,[input.file],rules,input.receipt.liveRoot);return routeTestFilesV1(input.root,files,readTestFileTablesV1(input.root,rules),rules);})();
 if(routes.length!==1)throw refuseBuildV1("invalid","remote-execution.one-native-cargo-route-required");
 const selected=routes[0]!;if(selected.file!==input.file||selected.mode!=="cargo"||!selected.runsOnHost||selected.selection?.program!=="repo")throw refuseBuildV1("invalid","remote-execution.exact-local-cargo-selection-required");
 return {root:input.root,cwd:input.root,args:selected.selection.arguments,receipt:input.receipt,manifest:input.manifest};
}

/** 🎯️ Identifies the selected native Cargo route against the caller-held root manifest. */
export function selectedNativeSourceV1(input:SelectionV1,ports:PortsV1={}):CargoSourceIdentityV1{
 return (ports.identity??cargoSourceIdentityV1)(selection(input,ports.route));
}

/** 🧰️ Identifies the same held selection with bounded native physical observations. */
export function observedNativeSourceV1(input:SelectionV1,observe:Parameters<typeof cargoSourceObservedIdentityV1>[1]):Promise<CargoSourceIdentityV1>{
 return cargoSourceObservedIdentityV1(selection(input),observe);
}
