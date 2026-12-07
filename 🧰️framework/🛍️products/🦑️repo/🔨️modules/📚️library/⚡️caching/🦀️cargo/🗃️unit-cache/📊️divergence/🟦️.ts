import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 📊️ The authored divergence classes: which key components make variants of one unit differ, and which canonical rules close each class.
 * @see ./🧬️schema/🔣️.json */
export const UNIT_DIVERGENCE_POLICY_V1=schema.definitions.Policy.const;
const policy=UNIT_DIVERGENCE_POLICY_V1,messages=schema.definitions.Messages.const;

/** 🔎️ The part of a unit-cache lookup record the report reads. */
export type DivergenceLookupV1=Readonly<{crate:string;outcome:string;components:Readonly<Record<string,string>>;values?:Readonly<Record<string,string>>}>;
/** 📉️ One class: the variants that disappear when exactly its components are made equal, and the rules that do so. */
export type DivergenceClassV1=Readonly<{name:string;collapsed:number;rules:readonly string[]}>;
/** 📊️ The report: crates (unit groups), compiled variants, the extra ones, every class, what remains when the classes that have rules are equal (`closed`) and when all are (`floor`). */
export type DivergenceReportV1=Readonly<{crates:number;variants:number;extra:number;classes:readonly DivergenceClassV1[];closed:number;floor:number}>;

const ignoredV1=(name:string):boolean=>policy.ignoredNames.includes(name)||policy.ignoredPrefixes.some(prefix=>name.startsWith(prefix));

/** 🔎️ Counts the variants of every unit that missed (a crate under one target) with the components of `masked` left out of what makes two compilations different. */
function variantsV1(groups:ReadonlyMap<string,readonly DivergenceLookupV1[]>,masked:ReadonlySet<string>):number{
 let total=0;
 for(const rows of groups.values())total+=new Set(rows.map(row=>JSON.stringify(Object.entries(row.components).filter(([name])=>!ignoredV1(name)&&!masked.has(name)).sort(([left],[right])=>left<right?-1:left>right?1:0)))).size;
 return total;
}

/** 📊️ Explains the duplicate compiles of a set of lookups: the variants of each unit and, per class, how many would be one unit if that class were equal.
 * @see ./🧪️tests/🐍️oracle/🐍️.py */
export function divergenceReportV1(rows:readonly DivergenceLookupV1[]):DivergenceReportV1{
 const groups=new Map<string,DivergenceLookupV1[]>();
 for(const row of rows)if(row.outcome==="miss"){const key=row.crate+"\u0000"+(row.values?.[policy.targetValue]??policy.hostTarget);(groups.get(key)??groups.set(key,[]).get(key)!).push(row);}
 const all=variantsV1(groups,new Set()),classes=policy.classes.map(row=>({name:row.name,rules:Object.freeze([...row.rules]),collapsed:all-variantsV1(groups,new Set(row.components))}));
 return Object.freeze({crates:groups.size,variants:all,extra:all-groups.size,classes:Object.freeze(classes.map(row=>Object.freeze(row))),closed:variantsV1(groups,new Set(policy.classes.filter(row=>row.rules.length>0).flatMap(row=>row.components))),floor:variantsV1(groups,new Set(policy.classes.flatMap(row=>row.components)))});
}

const fillV1=(text:string,values:Readonly<Record<string,string|number>>):string=>text.replace(/\{(\w+)\}/gu,(_,name:string)=>String(values[name]));

/** 🗣️ The report as lines in the language asked for; no language is assumed. */
export function describeDivergenceV1(report:DivergenceReportV1,language:"en"|"de"):readonly string[]{
 const text=messages[language],percent=(rest:number)=>report.variants===0?0:Math.round((report.variants-rest)*1000/report.variants)/10;
 return[fillV1(text.total,{variants:report.variants,crates:report.crates,extra:report.extra}),...report.classes.map(row=>fillV1(row.rules.length>0?text.closedClass:text.open,{name:(text.classes as Record<string,string>)[row.name]!,collapsed:row.collapsed,rules:row.rules.join(", ")})),fillV1(text.closed,{closed:report.closed,closedShare:percent(report.closed)}),fillV1(text.floor,{floor:report.floor,share:percent(report.floor)})];
}
