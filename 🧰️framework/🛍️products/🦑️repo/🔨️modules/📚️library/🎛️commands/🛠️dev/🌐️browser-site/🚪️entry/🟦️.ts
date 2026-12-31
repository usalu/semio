import {nativeBrowserSiteSelectionV1} from "../🧭️selection/🟦️.ts";

/** 🚪️ Dispatches the admitted release to its witnessed candidate or dependency metadata owner. */
export async function routeNativeBrowserSiteV1<T>(args:readonly string[],metadata:()=>Promise<void>,candidate:()=>Promise<T>):Promise<T|undefined>{
 const selection=nativeBrowserSiteSelectionV1(args);
 if(!selection)throw Error("Exact native site command required");
 if(selection.dependencyMetadata!==undefined){await metadata();return;}
 return candidate();
}
