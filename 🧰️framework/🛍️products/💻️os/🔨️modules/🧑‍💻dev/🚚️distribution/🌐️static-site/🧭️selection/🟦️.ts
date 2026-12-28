import { isAbsolute, join, resolve } from "node:path";

/** 🎯️ Requires the exact isolated catalog for a release-only local site. */
export function localSiteCatalogRootV1(products:string,variant:string,renderer:string,mode:string,catalog:string|undefined,hub:string|undefined,source:"provided"|"native"="provided"):string{
 if(!/^[a-z0-9]+(?:-[a-z0-9]+)*$/u.test(variant)||variant.length>64||renderer!=="react"||mode!=="release"||hub!==undefined)throw Error("A local site requires a release React variant and no hub");
 const expected=resolve(join(products,"browser","release","static-sites",variant,"session"));
 if(catalog===undefined&&source==="native")return expected;
 if(!catalog||!isAbsolute(catalog)||resolve(catalog)!==expected)throw Error("The local site requires its exact managed session catalog");
 return expected;
}
