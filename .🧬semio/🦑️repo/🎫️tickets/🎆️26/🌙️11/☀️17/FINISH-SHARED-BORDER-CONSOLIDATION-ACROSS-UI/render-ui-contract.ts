import { fileURLToPath } from "node:url";
import { renderUiContractTypegenV1 } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧬️contract/🧬️schema/🟦️projection/🖨️render/🟦️.ts";
import { writeGeneratedFileIfChanged } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🗂️files/🟦️.ts";

const mirror = fileURLToPath(new URL("../../../../../../../🧰️framework/🔨️modules/🛂️manifest/🤖️generated/📜️ui-contract/🟦️.ts", import.meta.url));
console.log(writeGeneratedFileIfChanged(mirror, renderUiContractTypegenV1()) ? "refreshed" : "unchanged");
