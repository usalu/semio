import {isMainModuleV1} from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🏁️main/🟦️.ts";
import {exitWithStatusOfV1} from "./🏁️exit/🟦️.ts";
import {runUnitCacheMainV1} from "./📜️core.ts";
export * from "./📜️core.ts";
if(isMainModuleV1(import.meta.url))exitWithStatusOfV1(()=>process.env.SEMIO_UNIT_CACHE_REMOTE==="off"?runUnitCacheMainV1(process.argv.slice(2),process.env,process.cwd()):Promise.resolve(1));
