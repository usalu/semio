import declaration from "./🔣️.json" with {type:"json"};
import {bootstrapUiAxes} from "../🎚️ui-axes/🟦️.ts";
import {bootstrapFlowCorePackage} from "../../../../../../💻️os/📦️packages/🟦️typescript/🔨️modules/🌊️flow/🕸️wasm/🌐️browser/📦️publication/🌱️bootstrap/🟦️.ts";

/** 🌱️ Publishes system-only source prerequisites before any graph or application import. */
export function publishBuildBootstrapSourcesV1(root:string):void {
  const publishers={bootstrapUiAxes,bootstrapFlowCorePackage};
  for(const source of declaration.sources){if(!Object.hasOwn(publishers,source.export))throw new Error("Declared captured bootstrap publisher required");publishers[source.export as keyof typeof publishers](root);}
}
