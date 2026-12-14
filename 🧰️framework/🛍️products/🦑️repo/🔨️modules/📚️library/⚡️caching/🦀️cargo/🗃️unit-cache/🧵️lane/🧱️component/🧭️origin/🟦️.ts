import {createHash} from "node:crypto";
import {realpathSync} from "node:fs";
import {isAbsolute,resolve} from "node:path";

/** 🧭️ Derives the full lane identity of an actual physical source root. */
export function componentOriginIdentityV1(sourceRoot:string):Readonly<{version:1;sourceRoot:string;digest:string}>{
 if(!isAbsolute(sourceRoot)||sourceRoot!==resolve(sourceRoot))throw Error("Absolute normalized component source required");const physical=realpathSync(sourceRoot),digest=createHash("sha256").update(physical).digest("hex");return Object.freeze({version:1,sourceRoot:physical,digest});
}
