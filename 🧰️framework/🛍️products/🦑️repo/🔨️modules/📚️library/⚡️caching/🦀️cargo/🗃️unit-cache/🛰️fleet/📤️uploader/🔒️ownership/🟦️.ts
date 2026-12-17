import {createHash} from "node:crypto";
import {lstatSync,realpathSync} from "node:fs";
import {dirname,join,resolve} from "node:path";
import {machinePathV1} from "../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {nativeImageRootV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import {requireMaterializedPathV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {cacheLedgerV1} from "../../../../../💾️storage/🧾️ledger/🟦️.ts";
import budget from "../../../../../💾️storage/🔒️enforcement/📦️budget/🔣️policy.json" with {type:"json"};
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const policy=schema.$defs.Policy.const;
/** 🪪️ Names the one drainer of an exact Rust image and unit root. */
export function rustUnitUploaderClaimNameV1(image:string,root:string):string{return policy.claimPrefix+createHash("sha256").update(image+"\0"+root).digest("hex").slice(0,policy.hashCharacters);}

/** 🧭️ Names the policy-derived unit root without reading or opening its image. */
export function rustUnitUploaderExpectedRootV1(workspace:string):string{
 if(resolve(workspace)!==workspace)throw Error("Canonical absolute workspace required");
 const area=cacheLedgerV1().areas.find(row=>row.id===policy.unitArea);if(area?.kind!=="nested"||area.partition!==policy.partition||!area.directory)throw Error("Declared Rust unit area required");
 return join(nativeImageRootV1(machinePathV1(workspace,budget.partitions.rust.directory)),area.directory);
}

/** 🔒️ Resolves the canonical host control claim for an authenticated checkout without opening or observing the Rust mount; the caller retains checkout and control-directory custody. */
export function rustUnitUploaderClaimLocationV1(workspace:string,unitRoot:string):Readonly<{directory:string;name:string}>{
 if(process.platform!=="darwin")throw Error("Darwin Rust image ownership required");
 if(resolve(workspace)!==workspace||resolve(unitRoot)!==unitRoot)throw Error("Canonical absolute workspace and unit root required");
 const ledger=cacheLedgerV1(),area=ledger.areas.find(row=>row.id===policy.unitArea),control=ledger.areas.find(row=>row.id===policy.controlArea);
 if(area?.kind!=="nested"||area.partition!==policy.partition||!area.directory||control?.kind!=="control"||!control.directory||control.root!=="native")throw Error("Declared Rust unit and host control areas required");
 const image=machinePathV1(workspace,budget.partitions.rust.directory),expected=rustUnitUploaderExpectedRootV1(workspace);
 if(unitRoot!==expected)throw Error("Exact canonical Rust unit root required");
 const directory=requireMaterializedPathV1(machinePathV1(workspace,ledger.roots.native.directory,control.directory)),host=dirname(image),facts=lstatSync(directory,{bigint:true}),parent=lstatSync(host,{bigint:true});
 if(!facts.isDirectory()||facts.isSymbolicLink()||!parent.isDirectory()||parent.isSymbolicLink()||facts.dev!==parent.dev||realpathSync(directory)!==directory||realpathSync(host)!==host)throw Error("Physical host control directory required");
 const name=rustUnitUploaderClaimNameV1(image,expected);requireMaterializedPathV1(join(directory,name+".lock"));
 return Object.freeze({directory,name});
}
