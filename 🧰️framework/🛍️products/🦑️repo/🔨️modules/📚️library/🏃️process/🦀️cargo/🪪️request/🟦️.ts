import{createHash}from"node:crypto";
import schema from"./🧬️schema/🔣️.json" with { type: "json" };
const valued=new Set(schema.definitions.Valued.enum),bare=new Set(schema.definitions.Bare.enum),build=new Set(schema.definitions.Build.enum),bytes=schema.definitions.Key.maxLength;
/** 🧾️ Reads the selectors of one Cargo request in argument order; arguments after `--` and flags without selection meaning are dropped. */
function selectors(args:readonly string[]):readonly(readonly[string,string|null])[]{
 const rows:[string,string|null][]=[];
 for(let index=1;index<args.length&&args[index]!=="--";index++){const arg=args[index]!,equals=arg.indexOf("="),flag=equals>0?arg.slice(0,equals):arg;if(bare.has(arg))rows.push([arg,null]);else if(valued.has(flag)){const value=equals>0?arg.slice(equals+1):args[++index];if(value!==undefined)rows.push([flag,value]);}}
 return rows;
}
/** 🔑️ Hashes a canonical JSON value into a bounded hexadecimal key. */
const key=(value:unknown)=>createHash("sha256").update(JSON.stringify(value)).digest("hex").slice(0,bytes);
/** 🪪️ Keys one Cargo request: `buildKey` names what the compiler output depends on (subcommand, target, profile, features, release), `requestKey` additionally names the selected packages and targets, so timing rows of concurrent launches stay apart and launches sharing one build stay comparable.
 * @see ./🧪️tests/🟦️.ts */
export function cargoRequestIdentityV1(args:readonly string[]):Readonly<{buildKey:string;requestKey:string}>{
 const rows=selectors(args),command=args[0]??"-";
 return Object.freeze({buildKey:key([command,rows.filter(([flag])=>build.has(flag))]),requestKey:key([command,rows])});
}
