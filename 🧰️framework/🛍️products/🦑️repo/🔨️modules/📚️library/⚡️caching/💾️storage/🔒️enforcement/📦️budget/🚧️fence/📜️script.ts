/** 🧪️ Test preload: refuses every write below the live repository state (`🟨️.mjs`) and fences the live store of the checkout holding this script, so no test reads or writes the repository's own images, caches or leases; private repositories below `.cache/test-sandbox` stay open. */
import {repositoryCheckoutRootV1} from "../🧭️root/🟦️.ts";
import {fenceRepositoryStoreV1} from "./🟦️.ts";
import {guardLiveStateV1} from "./🟨️.mjs";
import reinstall from "../../../../../🏗️build/⌨️command/🛂️admission/🧬️schema/🔁️reinstall.json" with {type:"json"};

const checkout=repositoryCheckoutRootV1(import.meta.dir);
process.env[reinstall.optOut]??=reinstall.optOutValue;
guardLiveStateV1(checkout===null?[]:[checkout]);
if(checkout!==null)fenceRepositoryStoreV1(checkout);
