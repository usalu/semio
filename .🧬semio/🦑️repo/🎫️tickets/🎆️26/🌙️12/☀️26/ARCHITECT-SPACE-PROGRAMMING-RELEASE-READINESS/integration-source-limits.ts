import {resolve} from "node:path";
import {limitsMeasureCrateV1,limitsReadCrateV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🦀️crates/🟦️.ts";
const root=resolve("."),manifest=process.argv[2];const unit=limitsReadCrateV1(root,manifest);if(!unit)throw Error("missing crate");const found=await limitsMeasureCrateV1(root,unit,{kinds:["test"]});console.log(JSON.stringify({crate:unit.name,lines:found?.source.lines?.value,bytes:found?.source.bytes?.value,files:found?.source.files?.value}));
