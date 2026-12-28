import {homedir} from "node:os";
import {isAbsolute,join} from "node:path";
import {requireMaterializedPathV1} from "../../../../🔒️leases/🎛️control/🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};

const protocol=schema.definitions.Protocol.const;

/** 🗂️ The machine-wide gate directory: one per user and shared by every checkout, so the whole machine is one admission domain. */
export function hostCapacityDirectoryV1(environment:Readonly<Record<string,string|undefined>>=process.env,platform:NodeJS.Platform=process.platform,home:string=homedir()):string{
 const override=environment[protocol.directoryEnvironment];
 if(override)return requireMaterializedPathV1(override);
 const base=platform==="darwin"?join(home,"Library","Caches"):platform==="win32"?environment.LOCALAPPDATA??join(home,"AppData","Local"):isAbsolute(environment.XDG_CACHE_HOME??"")?environment.XDG_CACHE_HOME!:join(home,".cache");
 return requireMaterializedPathV1(join(base,"semio","host-capacity"));
}
