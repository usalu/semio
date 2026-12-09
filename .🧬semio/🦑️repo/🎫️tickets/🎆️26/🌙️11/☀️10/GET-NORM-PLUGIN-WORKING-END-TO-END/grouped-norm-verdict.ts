export const normFullBatchesV1=[
 ["din4108","din16798","din18599","en1990","en1991"],
 ["en1992","en1993","en1994","en1995","en1996"],
 ["en1997","en1998","en1999","iso16757","vdi3805"],
] as const;

const remedy="the EN 1992 remedy applies and undoes with exact utilization, status and geometry revisions";
const routeName=(id:string)=>`the ${id} route loads, draws, round-trips its fixture picker, runs fault free, mounts its pane and shows no missing translation in en and de`;

/** 🧾️ Collects named Bun verdicts from separate output streams without retaining browser logs. */
export function normBatchVerdictV1(ids:readonly string[]){
 const expected=new Set([...ids.map(routeName),...(ids.includes("en1992")?[remedy]:[])]),seen=new Map<string,string[]>(),pending=["",""];
 const line=(value:string)=>{const match=value.replace(/\u001b\[[0-9;]*m/gu,"").replace(/\r$/u,"").match(/^\(([^)]+)\) (the (?:\S+ route loads, draws|EN 1992 remedy applies and undoes).+?)(?: \[[^\]]+\])?$/u);if(match){const rows=seen.get(match[2]!)??[];rows.push(match[1]!);seen.set(match[2]!,rows);}};
 return {
  push:(stream:0|1,text:string)=>{pending[stream]+=text;let end;while((end=pending[stream].indexOf("\n"))>=0){line(pending[stream].slice(0,end));pending[stream]=pending[stream].slice(end+1);}if(pending[stream].length>65536)pending[stream]=pending[stream].slice(-65536);},
  finish:()=>{for(const text of pending)if(text)line(text);const missing=[...expected].filter(name=>seen.get(name)?.length!==1||seen.get(name)?.[0]!=="pass"),unexpected=[...seen.keys()].filter(name=>!expected.has(name));return {ok:missing.length===0&&unexpected.length===0,missing,unexpected};},
 };
}
