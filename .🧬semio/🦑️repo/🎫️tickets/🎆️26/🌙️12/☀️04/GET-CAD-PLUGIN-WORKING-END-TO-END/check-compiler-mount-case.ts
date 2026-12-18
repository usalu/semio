import { lstatSync, realpathSync } from "node:fs";
import { join, resolve } from "node:path";
import { probeNativeDirectoryCaseSensitivityV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🟦️.ts";

const root=resolve(import.meta.dir,"../../../../../../..");
const directory=join(root,".cache","b","r");
const backing=join(directory,"fixed.dmg");
const payload=join(directory,"m");
const image=lstatSync(backing,{bigint:true});
const mount=lstatSync(payload,{bigint:true});
if(!image.isFile()||image.nlink!==1n||!mount.isDirectory()||image.dev===mount.dev)throw Error("Expected the regular Rust backing and a distinct mounted payload");
console.log(JSON.stringify({
  backing:realpathSync(backing),
  payload:realpathSync(payload),
  separateDevice:true,
  backingDirectoryCaseSensitive:probeNativeDirectoryCaseSensitivityV1(directory),
  payloadCaseSensitive:probeNativeDirectoryCaseSensitivityV1(payload),
}));
