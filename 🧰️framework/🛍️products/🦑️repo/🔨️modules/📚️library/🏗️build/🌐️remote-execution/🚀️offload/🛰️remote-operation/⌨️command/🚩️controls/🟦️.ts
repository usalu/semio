import controls from "./🔣️.json" with {type:"json"};

type ControlNameV1="target"|"platform"|"capability"|"headroom"|"memory"|"seconds"|"language";
type ControlV1=Readonly<{control:ControlNameV1;value:string|undefined}>;
const controlNames=Object.freeze({
 "--on":"target","--platform":"platform","--capability":"capability",
 "--headroom":"headroom","--memory":"memory","--seconds":"seconds","--language":"language",
} as const satisfies Record<string,ControlNameV1>);

/** 🤖️ The automatic worker selection token declared by the fleet command schema. */
export const automaticRemoteTargetV1=controls.automaticTarget;

/** 🪂️ Allows a local attempt unless the caller explicitly disabled fleet fallback. */
export function remoteRunLocalFallbackEnabledV1(environment:Readonly<Record<string,string|undefined>>):boolean{
 return environment.SEMIO_FLEET_RUN_FALLBACK!=="off";
}

function splitControls(args:readonly string[]):Readonly<{options:readonly ControlV1[];operands:readonly string[];literal:readonly string[]}>{
 const options:ControlV1[]=[],operands:string[]=[];
 for(let index=0;index<args.length;index++){
  const word=args[index]!;
  if(word==="--")return {options,operands,literal:args.slice(index+1)};
  const equal=word.indexOf("="),name=equal<0?word:word.slice(0,equal);
  if(!Object.hasOwn(controlNames,name)||!controls.options.includes(name)){operands.push(word);continue;}
  const value=equal<0?args[++index]:word.slice(equal+1);
  options.push({control:controlNames[name as keyof typeof controlNames],value});
 }
 return {options,operands,literal:[]};
}

/** 🚩️ Separates launcher controls after the operation verb from catalogue arguments and literal operands. */
export function splitRemoteRunControlsV1(args:readonly string[]){
 return splitControls(args.slice(1));
}

/** 🎯️ Identifies a named worker using the same option and literal boundary rules as the fleet command. */
export function hasExplicitRemoteTargetV1(args:readonly string[]):boolean{
 const target=splitControls(args).options.findLast(option=>option.control==="target")?.value;
 return target!==undefined&&target!==""&&target!==automaticRemoteTargetV1&&!target.startsWith("-");
}
