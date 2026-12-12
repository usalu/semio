import schema from "../🧬️schema/🔣️.json" with {type:"json"};

const S=schema.definitions.Shed.const;

/** 🛟️ The periodic tasks of the readiness supervisor: the two it keeps under pressure (`mirror` of the memory record, `collect` pickup of the fleet) and the four it pauses (`codes`, `census`, `sweep`, `watermark`). */
export type ReadyPeriodicTaskV1="mirror"|"collect"|"codes"|"census"|"sweep"|"watermark";

/** 🛟️ Which periodic tasks run while the host warden sheds load or not: a pure function of the declared `Shed` table, so the supervisor never adds disk and memory churn to a host that swaps, and never goes deaf to a collect request. A task of `urgent` runs even while shedding once the volume is short of its reserve (`diskShort`): a host that swaps fills its own disk with swap files, so pausing the disk watermark exactly then would keep it full for good.
 * @see ./🧪️tests/🟦️.ts, ./🧪️tests/🐍️.py the independent oracle */
export function readyPeriodicTasksV1(shedding:boolean,diskShort:boolean=false):Readonly<Record<ReadyPeriodicTaskV1,boolean>>{
 return Object.freeze(Object.fromEntries([...S.keep.map(name=>[name,true]),...S.shed.map(name=>[name,!shedding||diskShort&&S.urgent.includes(name)])])) as Readonly<Record<ReadyPeriodicTaskV1,boolean>>;
}

/** 🛟️ The bilingual line said when the supervisor starts or stops pausing its periodic tasks. */
export function readyShedNoticeV1(entering:boolean):string{
 const fill=(language:"en"|"de"):string=>entering?S.text.enter[language].replace("{tasks}",S.shed.join(", ")).replace("{kept}",S.keep.join(", ")):S.text.leave[language];
 return `${fill("en")} / ${fill("de")}`;
}

/** 🛟️ One look per tick: reads whether the warden sheds and whether the volume is short (a failed read means it does not and is not), says the line once per change and answers the tasks to run.
 * @see ./🧪️tests/🟦️.ts */
export function createReadyShedV1(input:Readonly<{shedding:()=>boolean;diskShort?:()=>boolean;say:(line:string)=>void}>):Readonly<{tick():Readonly<Record<ReadyPeriodicTaskV1,boolean>>}>{
 let current=false;
 return Object.freeze({tick(){
  let now=false;
  try{now=input.shedding();}catch{now=false;}
  if(now!==current){current=now;try{input.say(readyShedNoticeV1(now));}catch{}}
  let short=false;
  try{short=input.diskShort?.()===true;}catch{short=false;}
  return readyPeriodicTasksV1(now,short);
 }});
}
