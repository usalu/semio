import {createHash} from "node:crypto";
import schema from "../g28/🔣️.json" with {type:"json"};

/** 🪪️ The authored request policy: the options that take a value, the ones that only shape the output, and the words that only shape what runs after the build.
 * @see ./🧬️schema/🔣️.json */
export const CARGO_REQUEST_POLICY_V1=schema.definitions.Policy.const;
const policy=CARGO_REQUEST_POLICY_V1,valued=new Set<string>(policy.valued),joined=new Set<string>(policy.joined),outputOnly=new Set<string>(policy.outputOnly),runOnly=new Set<string>(policy.runOnly);

/** 🧩️ A cargo request split into what it builds, what it prints and what it runs afterwards. `builds` and `runs` are the canonical words; two requests with equal `builds` compile the same units, equal `builds` and `prints` print the same stream. */
export type CargoRequestShapeV1=Readonly<{subcommand:string;builds:readonly string[];prints:readonly string[];runs:readonly string[]}>;
/** 🔑️ The shape with the two digests: `buildKey` equal means one build serves both requests, `requestKey` equal means the two requests are the same request. */
export type CargoRequestIdentityV1=Readonly<{shape:CargoRequestShapeV1;buildKey:string;requestKey:string}>;

const digest=(value:unknown):string=>createHash("sha256").update(JSON.stringify(value)).digest("hex");
const unique=(rows:readonly string[]):string[]=>[...new Set(rows)].sort();

/** 🪪️ The identity of one cargo request (`argv` starts at the subcommand): the packages, features, profile, target and selection words build, `--color`/`--message-format`/verbosity print, and a test filter (positional words and everything after `--`), `--no-run`, `--no-fail-fast` and `--doc` run; a `test` request builds like its `--no-run` self, so an identical request that differs only in the filter reuses the built test binary and passes the filter at run time. Words this policy does not know count as build words, so a request is only ever merged with one that surely builds the same.
 * @see ./🧬️schema/🔣️.json */
export function cargoRequestIdentityV1(argv:readonly string[]):CargoRequestIdentityV1{
 const [subcommand="",...rest]=argv,cut=rest.indexOf("--"),own=cut<0?rest:rest.slice(0,cut),after=cut<0?[]:rest.slice(cut+1),runner=policy.runner.includes(subcommand);
 const builds:string[]=[],prints:string[]=[],runs:string[]=[],lists=new Map<string,string[]>();
 for(let index=0;index<own.length;index++){
  const word=own[index]!,equals=word.startsWith("--")?word.indexOf("="):-1,name=equals<0?word:word.slice(0,equals);
  if(valued.has(name)||valued.has(word.slice(0,2))&&!word.startsWith("--")&&word.length>2){
   const short=!word.startsWith("--")&&word.length>2&&valued.has(word.slice(0,2)),option=short?word.slice(0,2):name,value=short?word.slice(2):equals>=0?word.slice(equals+1):own[++index]??"";
   if(joined.has(option))lists.set(option,[...lists.get(option)??[],...value.split(/[\s,]+/u).filter(Boolean)]);
   else (outputOnly.has(option)?prints:builds).push(option+"="+value);
  }else if(runOnly.has(word))runs.push(word);
  else if(outputOnly.has(word))prints.push(word);
  else if(word.startsWith("-"))builds.push(word);
  else if(runner)runs.push("filter="+word);
  else builds.push(word);
 }
 const short:Record<string,string>={"-p":"--package","-F":"--features"};
 const merged=new Map<string,string[]>();for(const [option,values] of lists)merged.set(short[option]??option,[...merged.get(short[option]??option)??[],...values]);
 for(const [option,values] of merged)builds.push(option+"="+unique(values).join(","));
 const shape:CargoRequestShapeV1=Object.freeze({subcommand,builds:Object.freeze(unique(builds)),prints:Object.freeze(unique(prints)),runs:Object.freeze([...unique(runs.filter(row=>!row.startsWith("filter="))),...runs.filter(row=>row.startsWith("filter=")),...after.map(row=>"arg="+row)])});
 const build=subcommand==="test"||subcommand==="bench"?subcommand+"-build":subcommand;
 return Object.freeze({shape,buildKey:digest([build,shape.builds]),requestKey:digest([subcommand,shape.builds,shape.prints,shape.runs])});
}
