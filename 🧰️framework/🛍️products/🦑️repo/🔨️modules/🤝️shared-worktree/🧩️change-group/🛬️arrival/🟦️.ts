/** 🛬️ What an arrival from another machine took away: the daemon takes a put without a base over a known head as it comes. Pure: which arrival is looked at, which names of the head's author it lacks, which exports are gone and what the verdict is.
 * @see ./🧬️schema/🔣️.json
 * @see ./🗄️pass/🟦️.ts */
import {excludedPathV1} from "../../🧩️missing-half/🟦️.ts";
import {compileIgnoreV1,sharedV1} from "../../🚧️boundary/🟦️.ts";
import schema from "./🧬️schema/🔣️.json";
import texts from "./📖️texts/🔣️.json";

export const ARRIVAL_POLICY_V1=Object.freeze(schema.definitions.Policy.const);
export type ArrivalVerdictV1="fine"|"lost-names"|"gone-export"|"unknown"|"breaks-tools"|"unchecked";
export type ArrivalGoneV1=Readonly<{name:string;importers:readonly string[];testsOnly:boolean}>;

/** 🗣️ One text of the arrival pass with its placeholders filled, in English and German. */
export function arrivalTextV1(key:keyof typeof texts,values:Readonly<Record<string,string>>):Readonly<{en:string;de:string}>{
 const fill=(text:string):string=>text.replace(/\{(\w+)\}/gu,(_,name:string)=>values[name]??`{${name}}`);
 return{en:fill(texts[key].en),de:fill(texts[key].de)};
}

/** 🕵️ An arrival is looked at when it is a put of another machine than the hub over a known head with other content, without a base the journals know, on a shared file that is not generated. */
export function arrivalSuspiciousV1(at:Readonly<{path:string;origin:string;hub:string;operation:string;sha256:string|null;baseKnown:boolean;head:Readonly<{operation:string;sha256:string|null}>|undefined;ignoreText:string}>):boolean{
 if(at.origin===at.hub||at.operation!=="put"||at.head===undefined||at.head.operation!=="put"||at.head.sha256===null||at.baseKnown||at.head.sha256===at.sha256)return false;
 return !excludedPathV1(at.path,ARRIVAL_POLICY_V1.excludedSegments)&&sharedV1(at.path,false,compileIgnoreV1(at.ignoreText));
}

const TOKEN=/\/\/[^\n]*|\/\*[\s\S]*?\*\/|"((?:[^"\\\n]|\\.)*)"|'((?:[^'\\\n]|\\.){0,40})'|`((?:[^`\\]|\\.)*)`|([\p{L}_$][\p{L}\p{N}_$]*)/gu;

/** 🏷️ The names of a text: identifiers and short string literals, comments removed. */
export function arrivalNamesV1(text:string):ReadonlySet<string>{
 const names=new Set<string>();
 for(const match of text.matchAll(TOKEN)){
  const literal=match[1]??match[2]??match[3];
  if(match[4]!==undefined)names.add(match[4]);
  else if(literal!==undefined&&literal!==""&&literal.length<=ARRIVAL_POLICY_V1.shortLiteral)names.add(literal);
 }
 return names;
}

/** 📉️ The names the head's author added against the head's own base that are neither in the arriving text nor in a neighbouring file, where work may have moved; `lost` says whether that is most of them. */
export function arrivalLostNamesV1(headBase:string,head:string,put:string,neighbours:readonly string[]):Readonly<{added:number;absent:readonly string[];lost:boolean}>{
 const base=arrivalNamesV1(headBase),added=[...arrivalNamesV1(head)].filter(name=>!base.has(name)),here=arrivalNamesV1(put);
 let absent=added.filter(name=>!here.has(name));
 for(const text of neighbours){if(absent.length===0)break;const there=arrivalNamesV1(text);absent=absent.filter(name=>!there.has(name));}
 return{added:added.length,absent,lost:added.length>=ARRIVAL_POLICY_V1.minimumAddedNames&&absent.length*2>added.length};
}

/** 🧪️ Whether a path is a test. */
export const arrivalTestPathV1=(path:string):boolean=>/(?:^|\/)🧪️|\.test\.[a-z]+$/u.test(path);

/** ⚖️ The first that applies: the tools break, a used export is gone, the added work is gone, a check did not answer, the head has no known base, else fine. */
export function arrivalVerdictV1(at:Readonly<{after?:readonly string[];before?:readonly string[];gone:readonly ArrivalGoneV1[];headBaseKnown:boolean;lost:boolean;unchecked:boolean}>):ArrivalVerdictV1{
 if(at.after!==undefined&&at.before!==undefined&&at.after.some(finding=>!at.before!.includes(finding)))return "breaks-tools";
 if(at.gone.length>0)return "gone-export";
 if(at.lost)return "lost-names";
 if(at.unchecked)return "unchecked";
 return at.headBaseKnown?"fine":"unknown";
}
