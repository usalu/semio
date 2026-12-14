import { writeFileSync } from 'node:fs';
import { renderUiContractTypegenV1 } from '../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧬️contract/🧬️schema/🟦️projection/🖨️render/🟦️.ts';
const path = new URL('../../../../../../../🧰️framework/🔨️modules/🛂️manifest/🤖️generated/📜️ui-contract/🟦️.ts', import.meta.url);
writeFileSync(path, renderUiContractTypegenV1());
