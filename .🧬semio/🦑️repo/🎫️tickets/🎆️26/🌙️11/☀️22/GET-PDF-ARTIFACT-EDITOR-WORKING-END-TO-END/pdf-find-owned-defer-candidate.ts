export type FindOwner = Readonly<{controller:string;instance:string;mount:string;document:string;window:string;windowLife:string;generation:string;revision:string;visible:boolean}>;
const idFields=['controller','instance','mount','document','window','windowLife'] as const;
function valid(value:unknown):value is FindOwner {
 if(!value||typeof value!=='object')return false;
 const owner=value as Record<string,unknown>;
 if(!idFields.every(key=>typeof owner[key]==='string'&&(owner[key] as string).length>0))return false;
 if(typeof owner.generation!=='string'||!/^[1-9][0-9]{0,19}$/.test(owner.generation)||BigInt(owner.generation)>18446744073709551615n)return false;
 return typeof owner.revision==='string'&&/^[a-f0-9]{64}$/.test(owner.revision)&&owner.visible===true;
}
export function mayContinue(captured:unknown,current:unknown):boolean {
 if(!valid(captured)||!valid(current))return false;
 return idFields.every(key=>captured[key]===current[key])&&captured.generation===current.generation&&captured.revision===current.revision;
}
