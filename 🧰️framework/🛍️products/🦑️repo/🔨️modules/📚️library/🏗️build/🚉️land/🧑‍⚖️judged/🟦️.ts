/** 🧑‍⚖️ Who judged a merged text: only what the gates of the landing are known to have read counts, a test that ran without a known connection to the file does not.
 * @see ../🔁️recheck/🟦️.ts `landGateInputsV1` @see ../🔬️gates/🟦️.ts `LandGateRowV1` @see ./🧪️tests/🔣️.json */
import type {LandMergedV1} from "../🟦️.ts";
import type {LandSnapshotV1} from "../🔁️recheck/🟦️.ts";
import {landTextV1,type LandLanguageV1} from "../📖️texts/🟦️.ts";

/** ⚖️ What judged one file: the type check, the Rust gate, and the green test files whose import closure or named reads hold it. */
export type LandJudgesV1=Readonly<{types:boolean;rust:boolean;tests:readonly string[]}>;
/** 🧾️ One merged file of a landing with what judged its merged text. */
export type LandJudgedMergeV1=LandMergedV1&Readonly<{judged:LandJudgesV1}>;

const SCRIPT=/\.(?:ts|tsx|mts|cts|mjs|cjs|js)$/u,NAMED=3;

/** 🧑‍⚖️ What judged `path` in the run a snapshot describes. A gate counts when it passed and its recorded inputs name the file; the globs of a test (the folders beside it) are a guess about its reads and do not count, those of the Rust gate are the folders it compiles. */
export function landJudgesV1(path:string,snapshot:Pick<LandSnapshotV1,"inputs"|"rows">|undefined):LandJudgesV1{
 const passed=(id:string)=>snapshot?.rows.find(row=>row.id===id&&row.status==="passed"),names=(key:string):boolean=>snapshot?.inputs[key]?.includes(path)===true;
 const green=[...passed("tests")?.green??[]].filter(file=>names("test:"+file));
 return Object.freeze({types:SCRIPT.test(path)&&passed("typecheck")!==undefined&&names("typecheck"),rust:path.endsWith(".rs")&&passed("rust")!==undefined&&(snapshot!.inputs.rust??[]).some(input=>input!=="*"&&input!=="**"&&(input===path||input.includes("*")&&new Bun.Glob(input).match(path))),tests:Object.freeze([...new Set(green)].sort())});
}

/** 🧾️ The merged files with their judges, those nothing judged first. */
export function landJudgedV1(merged:readonly LandMergedV1[],snapshot:Pick<LandSnapshotV1,"inputs"|"rows">|undefined):readonly LandJudgedMergeV1[]{
 return Object.freeze(merged.map(row=>({...row,judged:landJudgesV1(row.path,snapshot)})).sort((left,right)=>Number(landHasJudgeV1(left.judged))-Number(landHasJudgeV1(right.judged))));
}

/** ❔️ Whether anything judged the file. */
export const landHasJudgeV1=(judged:LandJudgesV1):boolean=>judged.types||judged.rust||judged.tests.length>0;

/** 🗣️ One line per merged file: the ones nothing judged first, with the way to read them before they are live. */
export const landMergedLinesV1=(merged:readonly LandJudgedMergeV1[],language:LandLanguageV1):readonly string[]=>merged.map(({path,at,from,judged})=>{
 const source={path,time:at,from:from??landTextV1(language,"merged.unknown")};
 if(!landHasJudgeV1(judged))return landTextV1(language,"totals.merged-unjudged",source);
 const by=[...judged.types?[landTextV1(language,"merged.types")]:[],...judged.rust?[landTextV1(language,"merged.rust")]:[],...judged.tests.length?[landTextV1(language,"merged.tests",{count:judged.tests.length,files:judged.tests.slice(0,NAMED).join(", ")+(judged.tests.length>NAMED?", …":"")})]:[]];
 return landTextV1(language,"totals.merged",{...source,by:by.join("; ")});
});
