import {runUnitCacheMainV1} from "./📜️local.ts";
import {exitWithStatusOfV1} from "./🏁️exit/🟦️.ts";
exitWithStatusOfV1(()=>process.env.SEMIO_UNIT_CACHE_REMOTE==="off"?runUnitCacheMainV1(process.argv.slice(2),process.env,process.cwd()):Promise.resolve(1));
