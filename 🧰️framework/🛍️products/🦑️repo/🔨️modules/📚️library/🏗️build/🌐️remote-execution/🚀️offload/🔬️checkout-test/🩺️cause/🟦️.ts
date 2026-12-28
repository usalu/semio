/** 🩺️ Why a promotion of the sealed implementation failed, fit to be published: its kind, the kernel, the file and line, the first real error line, the exit code, the last output lines (cleaned of environment values, tokens and absolute paths, never file contents), since when and after how many attempts; and how long the next attempt waits.
 * @see ./🧬️schema/🔣️.json
 * @see ./🧪️vectors.json
 * @see ./🐍️.py */
import {dirname,isAbsolute,join} from "node:path";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

export const PROMOTION_CAUSE_POLICY_V1=schema.definitions.Policy.const;
const policy=PROMOTION_CAUSE_POLICY_V1;

export type PromotionCauseKindV1="disk"|"memory"|"seal"|"bundle"|"killed"|"timeout"|"error"|"exit"|"waiting";
/** 🧾️ The cause of one run of the promotion, without its history. `code` and `tail` (the last output lines, dropped ones included) are missing in records of older code; `same` stands for `error` in comparisons when the line carries changing numbers or digests. */
export type PromotionFaultV1=Readonly<{kind:PromotionCauseKindV1;kernel:string|null;at:string|null;file:string|null;error:string;code?:number|null;tail?:readonly string[];same?:string}>;
/** 🕰️ The cause with its history: since when this same cause fails and after how many attempts. */
export type PromotionCauseV1=PromotionFaultV1&Readonly<{sinceMs:number;attempts:number}>;
/** 📥️ What one failed run left: its output, its exit status, whether the time limit passed, and the folders to strip from paths. */
export type PromotionRunV1=Readonly<{output:string;code:number|null;expired:boolean;root:string;home:string}>;

const ansi=/\u001b\[[0-9;]*m/gu;

/** 🧼️ One line made publishable: folders become relative, secrets and environment values are redacted, the German half of a bilingual line is dropped, the length is bounded. Pure. */
export function promotionCleanV1(line:string,root:string,home:string):string{
 let text=line.replace(ansi,"").split(" / ")[0]!;
 if(root!=="")text=text.split(root+"/").join("");
 if(home!=="")text=text.replace(new RegExp(home.replace(/[.*+?^${}()|[\]\\]/gu,"\\$&")+"(?![\\w.-])","gu"),"~");
 for(const rule of policy.redact)text=text.replace(new RegExp(rule.pattern,"gu"+("flags" in rule?rule.flags:"")),rule.replace);
 return [...text.replace(/\s+/gu," ").trim()].slice(0,policy.errorCharacters).join("");
}

/** 🔬️ The cause of one failed run: the first visible line a kind matches, else the first that says `error`, else the last dropped `[capacity]` or `[implementation]` line a kind matches, else the last visible line; the stopper (time limit, signal) decides the kind before the lines do. Pure. */
export function promotionFaultV1(run:PromotionRunV1):PromotionFaultV1{
 const drop=policy.drop.map(pattern=>new RegExp(pattern,"u")),excerpt=policy.tail.exclude.map(pattern=>new RegExp(pattern,"u")),hidden=new RegExp(policy.hidden,"u");
 const all=run.output.split("\n").map(line=>line.replace(ansi,"")).filter(line=>line.trim()!==""),lines=all.filter(line=>!drop.some(rule=>rule.test(line)));
 const matched=(candidates:readonly string[]):Readonly<{kind:PromotionCauseKindV1;line:string}>|undefined=>{for(const rule of policy.kinds){const regex=new RegExp(rule.pattern,"u"),line=candidates.find(candidate=>regex.test(candidate));if(line!==undefined)return{kind:rule.kind as PromotionCauseKindV1,line};}return undefined;};
 const visible=matched(lines),said=visible?.line??lines.find(line=>/\b\w*(?:Error|error|panicked|fatal)\b/u.test(line)),unseen=said===undefined?matched(all.filter(line=>hidden.test(line)).reverse()):undefined;
 const kind=visible?.kind??unseen?.kind,found=said??unseen?.line;
 const stopped=run.expired?"timeout":run.code===null||run.code>128?"killed":undefined;
 const first=(pattern:string):RegExpExecArray|null=>{const regex=new RegExp(pattern,"u");for(const line of[...found===undefined?[]:[found],...lines]){const match=regex.exec(line);if(match!==null)return match;}return null;};
 const location=first(policy.location),kernel=first(policy.kernel);
 let file:string|null=null;
 for(const rule of policy.missing){const match=stopped===undefined?new RegExp(rule.pattern,"u").exec(found??""):null;if(match===null)continue;const named=match[rule.file]!,from=rule.from===0?undefined:match[rule.from]!;file=promotionCleanV1(from===undefined||isAbsolute(named)||!named.startsWith(".")?named:join(dirname(from),named),run.root,run.home);break;}
 const tail=all.filter(line=>!excerpt.some(rule=>rule.test(line))).slice(-policy.tail.lines).map(line=>promotionCleanV1(line,run.root,run.home)).filter(line=>line!=="");
 return Object.freeze({file,kind:stopped??kind??(found!==undefined?"error":"exit"),kernel:kernel?.[1]??null,at:location===null?null:promotionCleanV1(`${location[1]}:${location[2]}`,run.root,run.home),error:promotionCleanV1(found??lines.at(-1)??"",run.root,run.home),code:run.code,tail:Object.freeze(tail),...unseen===undefined?{}:{same:promotionCleanV1(unseen.line.replace(new RegExp(policy.volatile,"gu"),"#"),run.root,run.home)}});
}

/** 🕰️ The history of a failure. A missing export or file is first the other half of a change that has not arrived (`waiting`, no attempt counted) until `settleMilliseconds` passed with the same error. Afterwards, and for every other cause, the same place, error and exit code as before counts another attempt and keeps its beginning; another cause starts again. Pure. */
export function promotionCauseV1(fault:PromotionFaultV1,before:PromotionCauseV1|undefined,nowMs:number):PromotionCauseV1{
 const same=before!==undefined&&before.at===fault.at&&(before.same??before.error)===(fault.same??fault.error)&&(before.code??null)===(fault.code??null),sinceMs=same?before.sinceMs:nowMs;
 if(fault.file!==null&&nowMs-sinceMs<policy.settleMilliseconds)return Object.freeze({...fault,kind:"waiting",sinceMs,attempts:1});
 return Object.freeze({...fault,sinceMs,attempts:same&&before.kind!=="waiting"?before.attempts+1:1});
}

/** ⏳️ When unchanged sealed inputs are tried again after a run that ended at `atMs`: while waiting for the rest of a change at the end of the settle time, else after a wait that doubles with every attempt of the same cause, up to the maximum. Pure. */
export const promotionRetryAtV1=(cause:PromotionCauseV1,atMs:number):number=>cause.kind==="waiting"?cause.sinceMs+policy.settleMilliseconds:atMs+Math.min(policy.retry.maximumMilliseconds,policy.retry.initialMilliseconds*2**Math.max(0,cause.attempts-1));

/** 🗣️ The cause as one line in one language; a run that left no visible line is told by its exit code and its last dropped line. Pure. */
export function promotionCauseTextV1(language:"en"|"de",cause:PromotionCauseV1):string{
 const texts=policy.texts[language],fill=(text:string,values:Readonly<Record<string,string>>)=>text.replace(/\{(\w+)\}/gu,(_,key:string)=>values[key]??"");
 const silent=cause.kind==="exit"&&cause.error===""&&cause.code!=null,hidden=new RegExp(policy.hidden,"u"),last=silent?cause.tail?.findLast(line=>hidden.test(line)):undefined;
 const shortened=(line:string):string=>{const points=[...line];return points.length>policy.lastLineCharacters?points.slice(0,policy.lastLineCharacters-1).join("")+"…":line;};
 const error=silent?[fill(texts.code,{code:String(cause.code)}),last===undefined?"":fill(texts.last,{line:shortened(last)})].filter(part=>part!=="").join(", "):cause.error;
 return fill(cause.kind==="waiting"?texts.waiting:texts.line,{file:cause.file??"",kind:texts.kinds[cause.kind],kernel:cause.kernel===null?"":fill(texts.kernel,{kernel:cause.kernel}),at:cause.at===null?"":fill(texts.at,{at:cause.at}),error,since:new Date(cause.sinceMs).toISOString().slice(0,19)+"Z",attempts:String(cause.attempts)});
}
