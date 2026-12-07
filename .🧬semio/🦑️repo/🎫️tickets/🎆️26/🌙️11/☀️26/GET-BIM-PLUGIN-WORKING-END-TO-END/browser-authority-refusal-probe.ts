import { readComponentSourceVerdictV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts";
import { preparedComponentVerdict } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🟦️.ts";
const sourceVerdict = readComponentSourceVerdictV1(".cache/b/p/m/browser/prototype/modules/🏬️bim", ".");
console.log(JSON.stringify(preparedComponentVerdict({ pluginId: "bim", directoryPresent: true, descriptorPluginId: "bim", bridgePresent: true, artifactMarkerPresent: true, sourceVerdict }, { SEMIO_DEV_STALE_COMPONENT_POLICY: "serve", SEMIO_LANGUAGE: "en" })), sourceVerdict.kind === "stale" ? [sourceVerdict.changedCount, sourceVerdict.contractChangedCount, sourceVerdict.contractChanged] : "");
