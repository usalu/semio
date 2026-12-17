import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🧬️ Recognizes only a percent-encoded spelling of the administrative root. */
export function encodedAdministrativeRootV1(name:string):boolean{
 if(!name.includes("%"))return false;
 try{return decodeURIComponent(name)===schema.definitions.Policy.const.administrativeRoot;}catch{return false;}
}

/** 📋️ Selects the same source membership from live and retained checkout roots. */
export function playgroundSourceEntriesV1(names:readonly string[],excluded:ReadonlySet<string>,metadata:ReadonlySet<string>=new Set()):readonly string[]{
 return Object.freeze(names.filter(name=>!excluded.has(name)&&!metadata.has(name)&&!encodedAdministrativeRootV1(name)).sort());
}

/** 🧩️ Requires every declared source root in a verified retained checkout. */
export function retainedPlaygroundClosureCoveredV1(names:readonly string[],required:readonly string[]):boolean{const present=new Set(names);return required.length>0&&required.every(name=>present.has(name));}
