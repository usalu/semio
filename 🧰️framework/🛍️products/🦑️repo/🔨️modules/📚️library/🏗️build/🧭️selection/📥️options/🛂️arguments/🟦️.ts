import {buildOptionV1,buildOptionsV1,buildSelectorPatternV1} from "../🟦️.ts";
import schema from "../../🏃️run-many/🧬️schema/🔣️.json" with {type:"json"};
import { refuseBuildV1 } from "../../../📖️texts/🟦️.ts";
import placementSchema from "../../../../⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📍️placement/🧬️schema/🔣️.json" with {type:"json"};

const policy=schema.definitions.TaskArguments.const;
const values=new Set(policy.values),booleans=new Set(policy.booleans),optional=new Set(policy.optional);

/** 🚦️ Checks ordinary task flags before graph publication and leaves literal tail arguments untouched. */
export function validatePortableTaskArgumentsV1(args:readonly string[],start:number):void{
 let placementSeen=false;
 for(let index=start;index<args.length&&args[index]!=="--";index++){
  const argument=args[index]!;
  if(!argument.startsWith("-"))throw refuseBuildV1("invalid","selection.unexpected-build-argument-before",{argument:String(argument)});
  const equal=argument.indexOf("="),name=(equal<0?argument:argument.slice(0,equal)).replace(/^--?/u,""),value=equal<0?undefined:argument.slice(equal+1);
  if(name==="compiler-placement"){
   if(args[0]!=="run"||placementSeen||argument!==placementSchema.definitions.Protocol.const.flag)throw refuseBuildV1("invalid","selection.unsupported-build-option",{argument:String(argument)});
   placementSeen=true;
  }else if(values.has(name)){
   if(value===undefined&&(!args[index+1]||args[index+1]!.startsWith("-")))throw refuseBuildV1("failed","selection.build-option-requires-a-value",{argument:String(argument)});
   if(value===undefined)index++;
  }else if(booleans.has(name)){
   if(value!==undefined&&!["true","false"].includes(value))throw refuseBuildV1("failed","selection.build-option-requires-a-boolean",{argument:String(argument)});
   if(name==="bail"&&value===undefined&&["true","false"].includes(args[index+1]??""))index++;
  }else if(optional.has(name)){
   if(value===undefined&&args[index+1]&&!args[index+1]!.startsWith("-"))index++;
  }else throw refuseBuildV1("invalid","selection.unsupported-build-option",{argument:String(argument)});
 }
 const output=buildOptionV1(args,"output")??buildOptionV1(args,"output-style");
 for(const name of policy.patternOrder)for(const pattern of buildOptionsV1(args,[name]).flatMap(value=>value.split(",").filter(Boolean)))buildSelectorPatternV1(pattern,"");
 if(output&&!policy.outputStyle.includes(output))throw refuseBuildV1("invalid","selection.unsupported-build-output-style",{output:String(output)});
}
