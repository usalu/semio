import schema from "./🧬️schema/🔣️.json" with {type:"json"};

export type RustUnitLaunchV1=Readonly<{script:string;descriptor:string;unit:string}>;
export const rustUnitLaunchProtocolV1=schema.definitions.Protocol.const;
const {program,operation,descriptorFlag,unitFlag}=rustUnitLaunchProtocolV1;
const form=/^repo "([^"]+)" unit compile --descriptor "([^"]+)" --unit "([^"]+)"(?![\s\S])/u;
const rules=schema.definitions.Launch.properties;
const scriptPattern=new RegExp(rules.script.pattern,"u"),descriptorPattern=new RegExp(rules.descriptor.pattern,"u"),unitPattern=new RegExp(rules.unit.pattern,"u");

/** 🧱️ Writes the existing generated command bytes without changing graph or cache identity. */
export function rustUnitLaunchCommandV1({script,descriptor,unit}:RustUnitLaunchV1):string{
 return [program,JSON.stringify(script),...operation,descriptorFlag,JSON.stringify(descriptor),unitFlag,JSON.stringify(unit)].join(" ");
}

/** 🔡️ Reads the JSON-quoted subset whose words have the same meaning without a shell. */
export function readRustUnitLaunchV1(command:string):Readonly<{launch:RustUnitLaunchV1;argv:readonly string[]}>|undefined{
 const match=form.exec(command);
 if(!match)return undefined;
 const [,script,descriptor,unit]=match;
 if(!script||!descriptor||!unit||script.length>rules.script.maxLength||descriptor.length>rules.descriptor.maxLength
   ||!scriptPattern.test(script)||!descriptorPattern.test(descriptor)||!unitPattern.test(unit))return undefined;
 return {launch:{script,descriptor,unit},argv:[script,...operation,descriptorFlag,descriptor,unitFlag,unit]};
}
