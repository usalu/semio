import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {plugin} from "bun";
export const path=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/draft-replay.ts");
export const preimage="ea03d54c4b9846a411b84520c1a18a823ac243840adc548bad23177534bb104e";
const input=readFileSync(path,"utf8");if(createHash("sha256").update(input).digest("hex")!==preimage)throw Error("R159 draft preimage changed");
const scalar=resolve(import.meta.dirname,"ifc-earlier-property-scalar-ui.ts");
const anchor='    if (size === 1 && (command.kind === "undo" || command.kind === "redo"))';
if(input.split(anchor).length!==2)throw Error("scalar draft anchor changed");
export const source=`import {parseScalarDraft} from ${JSON.stringify(scalar)};\n`+input.replace(anchor,`    if(size===6&&command.kind==="setPrivateScalar"&&[command.product,command.set,command.relation,command.property].every(id=>typeof id==="bigint"&&id>0n&&id<=18446744073709551615n)&&new Set([command.product,command.set,command.relation,command.property]).size===4){
      const record=commandRecord(command.value),keys=Reflect.ownKeys(record),descriptors=Object.getOwnPropertyDescriptors(record);
      if(keys.length!==2||keys.some(key=>typeof key!=="string"||!("value" in descriptors[key]!)||!descriptors[key]!.enumerable)||!keys.includes("kind")||!keys.includes("value"))throw invalidCommand();
      const value=record.kind==="boolean"&&typeof record.value==="boolean"?{kind:"boolean" as const,value:record.value}:record.kind==="integer"&&typeof record.value==="string"?parseScalarDraft("IFCINTEGER",record.value):null;
      if(!value)throw invalidCommand();
      return {kind:"setPrivateScalar",product:command.product as bigint,set:command.set as bigint,relation:command.relation as bigint,property:command.property as bigint,value};
    }
${anchor}`);
export const postimage=createHash("sha256").update(source).digest("hex");
export function register(){plugin({name:"scalar-draft-shadow",setup(build){build.onLoad({filter:/draft-replay[.]ts$/},args=>args.path===path?{contents:source,loader:"ts"}:undefined);}});}
