import {readFileSync,readdirSync,statSync} from "node:fs";
import {join} from "node:path";
import policy from "../🔣️.json" with {type:"json"};
import {ADMISSION_POLICY_V1,quantileR7V1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts";

/** 🔮️ The calibrated memory model of one target class: a base, a cost per thousand active lines, a cost per declared dependency and the margin that covers the declared quantile of the calibration residuals, all in megabytes. */
export type LimitsModelV1=Readonly<{baseMegabytes:number;megabytesPerKloc:number;megabytesPerDependency:number;marginMegabytes:number}>;
/** 📍️ A target class of the model: native units and wasm32 units. */
export type LimitsClassV1=keyof typeof policy.predict.classes;
/** 📈️ One measured unit: thousands of active lines, declared dependencies and the recorded compile peak in megabytes. */
export type LimitsPointV1=Readonly<{kloc:number;dependencies:number;megabytes:number}>;
/** 🕰️ One recorded compile of a unit: its peak in megabytes, the active lines it had and when it ran. */
export type LimitsRecordV1=Readonly<{megabytes:number;lines:number;atMs:number}>;
/** 🔮️ A predicted peak and the evidence it follows: the unit's own recorded peaks scaled to its size (`history`) or the calibrated model. */
export type LimitsPredictionV1=Readonly<{megabytes:number;source:"history"|"model";targetClass:LimitsClassV1}>;
/** ✂️ How many crates of what size bring a predicted peak below a target. */
export type LimitsSplitV1=Readonly<{parts:number;partLines:number}>;

const rules=policy.predict;

/** 🎯️ The model class of a unit key target: wasm targets and every other target. */
export const limitsClassOfV1=(target:string):LimitsClassV1=>target.startsWith(rules.wasmPrefix)?"wasm32":"host";

const solve=(matrix:number[][],vector:number[]):number[]=>{
 const size=vector.length,rows=matrix.map((row,at)=>[...row,vector[at]!]);
 for(let column=0;column<size;column++){
  let pivot=column;
  for(let row=column+1;row<size;row++)if(Math.abs(rows[row]![column]!)>Math.abs(rows[pivot]![column]!))pivot=row;
  [rows[column],rows[pivot]]=[rows[pivot]!,rows[column]!];
  const lead=rows[column]![column]!;
  if(Math.abs(lead)<1e-12)return Array.from({length:size},()=>0);
  for(let row=0;row<size;row++){
   if(row===column)continue;
   const factor=rows[row]![column]!/lead;
   for(let at=column;at<=size;at++)rows[row]![at]!-=factor*rows[column]![at]!;
  }
 }
 return rows.map((row,at)=>row[size]!/row[at]!);
};

/** 📐️ Fits `megabytes = base + perKloc * kloc + perDependency * dependencies` by least squares (normal equations) and adds the declared quantile (R-7) of the non-negative residuals as the margin; the parameters are rounded to one decimal, the margin up to whole megabytes. Fewer points than parameters give no model. */
export function limitsFitV1(points:readonly LimitsPointV1[],quantile:number=rules.marginQuantile):LimitsModelV1|undefined{
 if(points.length<3)return undefined;
 const rows=points.map(point=>[1,point.kloc,point.dependencies]),gram=[0,1,2].map(left=>[0,1,2].map(right=>rows.reduce((sum,row)=>sum+row[left]!*row[right]!,0))),moment=[0,1,2].map(left=>rows.reduce((sum,row,at)=>sum+row[left]!*points[at]!.megabytes,0));
 const [base,perKloc,perDependency]=solve(gram,moment) as [number,number,number],residuals=points.map((point,at)=>point.megabytes-(base+perKloc*rows[at]![1]!+perDependency*rows[at]![2]!));
 const round=(value:number):number=>Math.round(value*10)/10;
 return {baseMegabytes:round(base),megabytesPerKloc:round(perKloc),megabytesPerDependency:round(perDependency),marginMegabytes:Math.ceil(Math.max(0,quantileR7V1(residuals,quantile)))};
}

/** 🔮️ The model's peak for a size: base plus the line and dependency costs plus the margin, rounded up. */
export const limitsModelPeakV1=(model:LimitsModelV1,kloc:number,dependencies:number):number=>Math.ceil(model.baseMegabytes+model.megabytesPerKloc*kloc+model.megabytesPerDependency*dependencies+model.marginMegabytes);

/** 🔮️ The predicted compile peak of a unit at its current size. With recorded compiles the headroom times the declared quantile of the newest window of peaks is scaled by the growth of the active lines since the newest record (the part above the model base grows with the code); without a record the calibrated model decides. */
export function limitsPredictV1(input:Readonly<{targetClass:LimitsClassV1;lines:number;dependencies:number;history:readonly LimitsRecordV1[]}>,model:LimitsModelV1=rules.classes[input.targetClass],admission:Readonly<{headroom:number;window:number;quantile:number}>=ADMISSION_POLICY_V1):LimitsPredictionV1{
 const recent=[...input.history].sort((a,b)=>a.atMs-b.atMs).slice(-admission.window),newest=recent.at(-1);
 if(newest===undefined)return {megabytes:limitsModelPeakV1(model,input.lines/1000,input.dependencies),source:"model",targetClass:input.targetClass};
 const recorded=Math.ceil(admission.headroom*quantileR7V1(recent.map(row=>row.megabytes),admission.quantile)),grown=newest.lines>0?Math.max(0,recorded-model.baseMegabytes)*input.lines/newest.lines+Math.min(recorded,model.baseMegabytes):recorded;
 return {megabytes:Math.ceil(grown),source:"history",targetClass:input.targetClass};
}

/** ✂️ The fewest equal parts whose predicted peaks (base plus the grown part divided by the parts) stay at or below the target, at least two, and the active lines of one part. */
export function limitsSplitV1(megabytes:number,lines:number,baseMegabytes:number,targetMegabytes:number):LimitsSplitV1{
 const room=Math.max(1,targetMegabytes-baseMegabytes),parts=Math.max(2,Math.ceil(Math.max(0,megabytes-baseMegabytes)/room));
 return {parts,partLines:Math.ceil(lines/parts)};
}

/** ⏱️ The recorded compiles of the build telemetry, per unit name (underscores) and class, each with its peak, active lines and time; every `units-*.jsonl` of the folder, none older than the declared age, unreadable files and lines skipped. */
export function limitsRecordsV1(directory:string,nowMs:number,limits:typeof policy=policy):ReadonlyMap<string,readonly LimitsRecordV1[]>{
 const records=new Map<string,LimitsRecordV1[]>();let names:string[]=[];
 try{names=readdirSync(directory).filter(name=>name.startsWith(limits.telemetry.prefix)&&name.endsWith(limits.telemetry.suffix)&&name.length>limits.telemetry.prefix.length+limits.telemetry.suffix.length).sort();}catch{return records;}
 for(const name of names){
  let source="";
  try{if(statSync(join(directory,name)).size>limits.telemetry.maximumBytes)continue;source=readFileSync(join(directory,name),"utf8");}catch{continue;}
  for(const line of source.split("\n")){
   if(line.length===0)continue;
   let row:{key?:string;peakRssBytes?:number;atMs?:number;lines?:number};
   try{row=JSON.parse(line);}catch{continue;}
   const [head="",target=""]=String(row.key??"").split("|"),unit=head.includes("@")?head.split("@")[1]!:head,atMs=Number(row.atMs??0);
   if(unit===""||typeof row.peakRssBytes!=="number"||typeof row.lines!=="number"||nowMs-atMs>limits.memory.maximumAgeDays*86400_000)continue;
   const key=unit+"|"+limitsClassOfV1(target),rows=records.get(key)??[];
   rows.push({megabytes:Math.round(row.peakRssBytes/1048576),lines:row.lines,atMs});records.set(key,rows);
  }
 }
 return records;
}
