import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🧬️ Recognizes only a percent-encoded spelling of the administrative root. */
export function encodedAdministrativeRootV1(name:string):boolean{
 if(!name.includes("%"))return false;
 try{return decodeURIComponent(name)===schema.definitions.Policy.const.administrativeRoot;}catch{return false;}
}
