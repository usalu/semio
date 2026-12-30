const MAXIMUM_LINES=20,MAXIMUM_CHARACTERS=300;
const SECRETS:readonly(readonly[RegExp,string])[]=[
 [/(\/\/)[^\/\s:@]+(:[^\/\s@]*)?@/gu,"$1***@"],
 [/\b(authorization|bearer)(\s*[:=]?\s+)[A-Za-z0-9._~+\/=-]{8,}/giu,"$1$2***"],
 [/([A-Za-z0-9_-]*(?:token|secret|password|passwd|api[_-]?key|_authToken)[A-Za-z0-9_-]*["']?\s*[:=]\s*["']?)[^\s"',;]+/giu,"$1***"],
 [/\b(?:(?:npm|ghp|gho|ghs|sk)[_-][A-Za-z0-9]{16,}|github_pat_[A-Za-z0-9_]{20,})/gu,"***"],
];

/** 🧾️ Keeps the newest lines a child printed, each bounded and without credentials, so a failed run can say what happened.
 * @see ./🧪️tests/🟦️.ts */
export function failureTailV1():Readonly<{add(line:string):void;lines():readonly string[]}>{
 const kept:string[]=[];
 return{add(line){
  const text=SECRETS.reduce((value,[pattern,replacement])=>value.replace(pattern,replacement),line).replace(/\s+$/u,"").slice(0,MAXIMUM_CHARACTERS);
  if(text&&kept.push(text)>MAXIMUM_LINES)kept.shift();
 },lines:()=>[...kept]};
}
