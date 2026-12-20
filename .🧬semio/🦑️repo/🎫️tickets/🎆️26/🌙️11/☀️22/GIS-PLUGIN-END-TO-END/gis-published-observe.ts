import {resolve} from "node:path";
process.env.SEMIO_PLUGIN_CATALOG=resolve("✏️s/🧑‍💻dev/🧩️catalog/🤖️generated");
const {browserProductRootsV1}=await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/📂️paths/🟦️.ts");
const {stagedComponentFacts}=await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🔍️freshness/🟦️.ts");
const {preparedComponentVerdict}=await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🟦️.ts");
for(const mode of ["prototype","release"] as const){const roots=browserProductRootsV1(process.cwd(),mode);const facts=stagedComponentFacts(roots.modules,"gis",process.cwd());console.log(JSON.stringify({mode,roots,verdict:preparedComponentVerdict(facts,{})}));}
