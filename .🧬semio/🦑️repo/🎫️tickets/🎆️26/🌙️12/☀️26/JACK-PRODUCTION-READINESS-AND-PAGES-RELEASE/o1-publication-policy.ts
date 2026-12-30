/** 🧷️ Admits only the exact selected source base, final bytes, or explicitly owned predecessor bytes. */
export function publicationSourceAllowedV1(actual:string|null,base:string|null,final:string|null,predecessor:string|null):boolean{
 if(actual===null)return final===null||base===null;
 return actual===base||actual===final||actual===predecessor;
}
