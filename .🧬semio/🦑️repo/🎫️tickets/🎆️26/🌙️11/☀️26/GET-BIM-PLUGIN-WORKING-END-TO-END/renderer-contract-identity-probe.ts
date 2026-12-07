import { hostGuestContractIdentityV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🤝️host-guest-contract/🟦️.ts";
const started = performance.now();
console.log(await hostGuestContractIdentityV1(process.cwd()), Math.round(performance.now() - started), "ms");
