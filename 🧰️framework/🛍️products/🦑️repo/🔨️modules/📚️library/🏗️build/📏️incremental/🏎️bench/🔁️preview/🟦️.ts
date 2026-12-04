import definition from "./🧬️schema/🔣️.json" with {type:"json"};
import {profileProcessLinesV1,projectPhaseTimeV1,type ProfileProcessV1} from "../../../⏱️profile/📐️timeline/🟦️.ts";

type LatencyProfileDocumentV1=ProfileProcessV1;

export type PreviewPhaseV1="admission"|"compilation"|"linking"|"publication"|"testStart"|"other"|"uncovered";
export type PreviewTextV1=Readonly<{en:string;de:string}>;
export type PreviewScenarioV1=Readonly<{id:string;option:string;title:PreviewTextV1}>;
export type PreviewObservationV1=Readonly<{wallMs:number;processes:number;phases:Readonly<Record<PreviewPhaseV1,number>>}>;
export type PreviewSampleV1=Readonly<{run:number;exit:number|null;wallMs:number;processes:number;phases:Readonly<Record<PreviewPhaseV1,number>>}>;
export type PreviewRowV1=Readonly<{phase:PreviewPhaseV1;medianMs:number;slowestMs:number;share:number}>;
export type PreviewSummaryV1=Readonly<{runs:number;failed:number;medianWallMs:number|null;slowestWallMs:number|null;rows:readonly PreviewRowV1[]}>;
export type PreviewResultV1=Readonly<{scenario:string;status:"ran"|"failed";reason?:string;samples:readonly PreviewSampleV1[];summary:PreviewSummaryV1}>;
export type PreviewReportV1=Readonly<{version:1;started:string;project:string;host:Readonly<{cpus:number;memoryMb:number;loadPerCore:number|null}>;results:readonly PreviewResultV1[]}>;

/** 🔁️ The schema of the edit to preview cycle: the phase table, the scenarios and the policy numbers; the same document drives this module, the validators of every language and the oracle.
 * @see ./🧬️schema/🔣️.json */
export const previewSchemaV1=definition;
/** 📜️ The declared policy: the profile switch, the run bounds and the options of `repo bench preview`. */
export const PREVIEW_POLICY_V1=definition.definitions.Policy.const;
/** 🗂️ The declared phases with the profile phase prefixes each one owns; the first phase owning a prefix of a profile phase takes it. */
export const PREVIEW_PHASES_V1=definition.definitions.Phases.const as readonly Readonly<{id:PreviewPhaseV1;prefixes:readonly string[];title:PreviewTextV1}>[];
/** 🎬️ The declared scenarios and the option that names the file each one edits. */
export const PREVIEW_SCENARIOS_V1=definition.definitions.Scenarios.const as readonly PreviewScenarioV1[];

const both=(english:string,german:string)=>`${english}\n${german}`,ids=PREVIEW_PHASES_V1.map(row=>row.id),round=(value:number)=>Math.round(value*10)/10;

/** 🧭️ The phase a profile phase belongs to: the first declared phase owning a prefix of the name, `other` when none does. */
export function previewPhaseOfV1(phase:string):PreviewPhaseV1{
 for(const row of PREVIEW_PHASES_V1)if(row.prefixes.some(prefix=>phase.startsWith(prefix)))return row.id;
 return "other";
}

/** 📈️ The median of the numbers, null when there are none. */
export function previewMedianV1(values:readonly number[]):number|null{
 const sorted=[...values].sort((a,b)=>a-b);
 if(!sorted.length)return null;
 const mid=sorted.length>>1;
 return sorted.length%2?sorted[mid]!:(sorted[mid-1]!+sorted[mid]!)/2;
}

/** ⏱️ Reduces the profile documents of one run to time per phase (every covered instant is owned once by the innermost phase of the latest process, so nested phases are never counted twice) and the time no phase covers (outer wall minus the covered time, never below zero). */
export function previewObserveV1(documents:readonly LatencyProfileDocumentV1[],wallMs:number):PreviewObservationV1{
 const phases=Object.fromEntries(ids.map(id=>[id,0])) as Record<PreviewPhaseV1,number>,timeline=projectPhaseTimeV1(documents,wallMs,()=>false);
 for(const [phase,duration] of timeline.phases)phases[previewPhaseOfV1(phase)]+=duration;
 phases.uncovered=timeline.uncovered;
 for(const id of ids)phases[id]=round(phases[id]);
 return Object.freeze({wallMs:round(wallMs),processes:timeline.processes,phases:Object.freeze(phases)});
}

/** 📖️ Reads the profile documents out of the error output of a run. */
export function previewParseProfileV1(text:string):readonly LatencyProfileDocumentV1[]{return profileProcessLinesV1(text);}

/** 🧮️ The attribution table of the runs that exited 0: the median wall time and the slowest cycle, and for every phase its median, its time inside the slowest cycle and its share of the median cycle; no such run leaves an empty table. */
export function previewSummaryV1(samples:readonly PreviewSampleV1[]):PreviewSummaryV1{
 const good=samples.filter(sample=>sample.exit===0);
 if(!good.length)return Object.freeze({runs:samples.length,failed:samples.length,medianWallMs:null,slowestWallMs:null,rows:Object.freeze([])});
 const wall=previewMedianV1(good.map(sample=>sample.wallMs))!,slowest=good.reduce((best,sample)=>sample.wallMs>best.wallMs?sample:best);
 const rows=ids.map(phase=>{const median=previewMedianV1(good.map(sample=>sample.phases[phase]))!;return Object.freeze({phase,medianMs:round(median),slowestMs:round(slowest.phases[phase]),share:wall===0?0:Math.round(median/wall*1000)/1000});});
 return Object.freeze({runs:samples.length,failed:samples.length-good.length,medianWallMs:round(wall),slowestWallMs:round(slowest.wallMs),rows:Object.freeze(rows)});
}

/** 🎬️ Picks the scenarios whose file option is given (all declared ones when `--scenarios` is absent); a named scenario without its file or an unknown name is refused in both languages. */
export function previewSelectV1(files:Readonly<Record<string,string|undefined>>,named:readonly string[]|"all"):readonly Readonly<{scenario:PreviewScenarioV1;file:string}>[]{
 const known=PREVIEW_SCENARIOS_V1.map(row=>row.id),unknown=named==="all"?[]:named.filter(name=>!known.includes(name));
 if(unknown.length)throw Error(both(`Unknown scenario: ${unknown.join(", ")} (${known.join("|")}|all)`,`Unbekanntes Szenario: ${unknown.join(", ")} (${known.join("|")}|all)`));
 const picked=PREVIEW_SCENARIOS_V1.filter(row=>named==="all"?files[row.option]!==undefined:named.includes(row.id));
 for(const row of picked)if(files[row.option]===undefined)throw Error(both(`Scenario ${row.id} needs ${row.option}`,`Szenario ${row.id} braucht ${row.option}`));
 if(!picked.length)throw Error(both(`Name at least one file: ${PREVIEW_SCENARIOS_V1.map(row=>row.option).join(", ")}`,`Mindestens eine Datei angeben: ${PREVIEW_SCENARIOS_V1.map(row=>row.option).join(", ")}`));
 return picked.map(row=>Object.freeze({scenario:row,file:files[row.option]!}));
}

/** ✏️ The scripted no-op edit of run number `run`: the file with that many trailing newlines added, so every run is a new input that changes no behaviour. */
export function previewEditV1(content:string,run:number):string{return content+"\n".repeat(run);}

/** 🖨️ Renders the report as the attribution table per scenario in one language. */
export function previewRenderV1(report:PreviewReportV1,language:"en"|"de"):string{
 const de=language==="de",title=(id:PreviewPhaseV1)=>PREVIEW_PHASES_V1.find(row=>row.id===id)!.title[language],lines:string[]=[de?`Änderung bis Vorschau: ${report.project}`:`Edit to preview: ${report.project}`];
 for(const result of report.results){
  const name=PREVIEW_SCENARIOS_V1.find(row=>row.id===result.scenario)?.title[language]??result.scenario,summary=result.summary;
  lines.push("",`${name} (${summary.runs-summary.failed}/${summary.runs} ${de?"Läufe":"runs"})`);
  if(summary.medianWallMs===null){lines.push(de?`  kein erfolgreicher Lauf${result.reason?`: ${result.reason}`:""}`:`  no successful run${result.reason?`: ${result.reason}`:""}`);continue;}
  lines.push(de?`  Median ${summary.medianWallMs} ms, langsamster ${summary.slowestWallMs} ms`:`  median ${summary.medianWallMs} ms, slowest ${summary.slowestWallMs} ms`,`  ${de?"Phase":"Phase"} | ${de?"Median":"median"} ms | ${de?"langsamster":"slowest"} ms | ${de?"Anteil":"share"}`);
  for(const row of summary.rows)lines.push(`  ${title(row.phase)} | ${row.medianMs} | ${row.slowestMs} | ${Math.round(row.share*1000)/10} %`);
 }
 return lines.join("\n");
}
