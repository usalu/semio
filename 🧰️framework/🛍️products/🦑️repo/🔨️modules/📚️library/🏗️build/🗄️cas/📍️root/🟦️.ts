import {homedir} from "node:os";
import {join} from "node:path";

/** 🏠️ The host store root: `SEMIO_CAS_ROOT`, else `%LOCALAPPDATA%\semio\cas` on Windows and `~/.cache/semio/cas` elsewhere; one root serves every workspace of the user. */
export function casRootV1(environment:Readonly<Record<string,string|undefined>>=process.env,platform:NodeJS.Platform=process.platform,home:string=homedir()):string{
 const explicit=environment.SEMIO_CAS_ROOT;if(explicit)return explicit;
 if(platform==="win32")return join(environment.LOCALAPPDATA??join(home,"AppData","Local"),"semio","cas");
 return join(home,".cache","semio","cas");
}
