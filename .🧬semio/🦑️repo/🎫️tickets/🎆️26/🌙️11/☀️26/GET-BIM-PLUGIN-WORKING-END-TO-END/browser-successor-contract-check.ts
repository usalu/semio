import {resolve} from "node:path";
import {hostGuestContractIdentityV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🤝️host-guest-contract/🟦️.ts";
const roots=process.argv.slice(2);
if(roots.length!==2)throw Error("Exactly two source roots required");
const [host,cut]=await Promise.all(roots.map(root=>hostGuestContractIdentityV1(resolve(root))));
console.log(JSON.stringify({version:1,host,cut,match:host.schema===cut.schema&&host.digest===cut.digest}));

