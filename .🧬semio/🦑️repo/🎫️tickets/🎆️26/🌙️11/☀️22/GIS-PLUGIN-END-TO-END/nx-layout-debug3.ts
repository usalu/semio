import {pinHostFreeBytesForSizingV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🟦️.ts";pinHostFreeBytesForSizingV1(200*1073741824);
import * as owner from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🔌️nx/📦️graph/🟦️.ts";
import fixture from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🔌️nx/📦️graph/🧪️tests/🔣️.json";
const f=fixture as any,base=structuredClone(f.retainedInactiveBase),command=structuredClone(f.retainedInactiveCommand);
try{const r=(owner as any).readNxGraphCurrentMaintenanceCommandV1(base.root,command);console.log("command ok",r.operation);}catch(e){console.log("COMMAND",String((e as Error).message));}
try{(owner as any).readNxGraphCurrentMaintenanceObservationV1(base.root,base.intent,base.observation);console.log("obs ok");}catch(e){console.log("OBS",String((e as Error).message));}
