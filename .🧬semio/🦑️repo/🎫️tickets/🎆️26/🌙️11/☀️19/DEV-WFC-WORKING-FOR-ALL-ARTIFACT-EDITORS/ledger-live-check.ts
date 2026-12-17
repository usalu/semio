import {cacheLedgerV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🧾️ledger/🟦️.ts";
const ledger=cacheLedgerV1();console.log(JSON.stringify({repository:ledger.roots.repository.maximumBytes,implementation:ledger.areas.find(area=>area.id==="implementation")?.budget}));
