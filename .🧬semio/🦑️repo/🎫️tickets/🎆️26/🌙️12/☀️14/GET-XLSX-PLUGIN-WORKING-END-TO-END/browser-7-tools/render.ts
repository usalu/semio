import { mkdirSync, writeFileSync } from "node:fs";
import { dirname } from "node:path";
const R = "/Users/ueli/Documents/semio", Z = "/private/tmp/claude-501/s/738254330466/scratchpad";
const { renderUiContractTypegenV1 } = await import(`${R}/🧰️framework/🔨️modules/🖱️ui/🧬️contract/🧬️schema/🟦️projection/🖨️render/🟦️.ts`);
const out = `${Z}/browser-7/tree/🧰️framework/🔨️modules/🛂️manifest/🤖️generated/📜️ui-contract/🟦️.ts`;
mkdirSync(dirname(out), { recursive: true });
writeFileSync(out, renderUiContractTypegenV1());
