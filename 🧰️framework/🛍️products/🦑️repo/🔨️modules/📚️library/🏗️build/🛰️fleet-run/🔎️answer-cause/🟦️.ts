import policy from "./🔣️.json" with {type:"json"};

/** 🔎️ What a worker's printed answer showed: the tail, whether its exit was zero, whether a totals line was found and whether the totals line read back into a closed result that says the same as the exit.
 * @see ./🧬️schema/🔣️.json */
export type UnreadableAnswerV1=Readonly<{tail:string;passed:boolean;totals:boolean;parsed:"none"|"invalid"|"agrees"|"disagrees"}>;

const textOf=(name:string,language:"en"|"de"):string=>policy.causes.find(row=>row.name===name)!.text[language];

/** 🔎️ Names the one cause of an unreadable answer, first rule first: no output, a crash text without totals, no totals line, a totals line that disagrees with the exit, a totals line that breaks the result schema. `undefined` for an answer that reads. */
export function unreadableAnswerCauseV1(answer:UnreadableAnswerV1):string|undefined{
 const text=answer.tail.toLowerCase();
 for(const row of policy.causes){
  if(row.when==="empty"&&answer.tail.trim()==="")return row.name;
  if(row.when==="crash"&&!answer.totals&&!answer.passed&&policy.crash.some(word=>text.includes(word)))return row.name;
  if(row.when==="no-totals"&&!answer.totals)return row.name;
  if(row.when==="mismatch"&&answer.totals&&answer.parsed==="disagrees")return row.name;
  if(row.when==="invalid"&&answer.totals&&answer.parsed==="invalid")return row.name;
 }
 return undefined;
}

/** 🗣️ The words of a cause in the language of the run. */
export function unreadableAnswerTextV1(cause:string,language:"en"|"de"):string{return policy.causes.some(row=>row.name===cause)?textOf(cause,language):cause;}
