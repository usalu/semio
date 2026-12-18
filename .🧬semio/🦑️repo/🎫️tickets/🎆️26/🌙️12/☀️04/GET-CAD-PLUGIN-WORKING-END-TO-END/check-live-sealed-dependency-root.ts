import {resolve} from "node:path";
import {sealedEntryOfV1,readSealedPointerV1,invalidSealedSourcePointerV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🟦️.ts";
const root=resolve(import.meta.dir,"../../../../../../..");
const entry=sealedEntryOfV1(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/📦️dependencies/🟦️.ts");
console.log(JSON.stringify({foreign:invalidSealedSourcePointerV1(entry),selected:readSealedPointerV1(entry)?.digest??null}));
