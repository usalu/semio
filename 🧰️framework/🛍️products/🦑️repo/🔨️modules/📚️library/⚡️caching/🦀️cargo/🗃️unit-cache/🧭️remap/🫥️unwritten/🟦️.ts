import {readdirSync} from "node:fs";
import {isAbsolute} from "node:path";
import policy from "./🔣️.json" with {type:"json"};

type Environment=Readonly<Record<string,string|undefined>>;

/** 🫥️ The compiler's environment with every listed name that holds the unit's empty `OUT_DIR` given the neutral directory name: `--remap-path-prefix` does not reach the value of `env!`, so the path of the lane would be part of the output, and every dependent would miss in every new lane.
 * @see ./🔣️.json
 * @see https://doc.rust-lang.org/cargo/reference/build-scripts.html#rustc-env */
export function unwrittenOutDirectoryEnvironmentV1(environment:Environment):Environment{
 const directory=environment.OUT_DIR;
 if(directory===undefined||!isAbsolute(directory))return environment;
 const named=policy.names.filter(row=>environment[row.name]===directory&&row.unless.every(name=>environment[name]===undefined));
 if(named.length===0)return environment;
 try{if(readdirSync(directory).length>0)return environment;}catch{return environment;}
 return Object.freeze({...environment,...Object.fromEntries(named.map(row=>[row.name,policy.directory]))});
}
