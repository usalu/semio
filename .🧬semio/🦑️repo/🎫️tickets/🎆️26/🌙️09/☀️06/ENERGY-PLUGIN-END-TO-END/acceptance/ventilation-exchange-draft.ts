/** 🌬️ Draft release acceptance for authored ventilation through both EnergyPlus formats. */
import {mkdtempSync} from "node:fs";
import {join} from "node:path";
import {command,download,fresh,openFile} from "./files.ts";
import {example,until,type Context,type Scenario} from "./lib.ts";
import {control,counts,families,pick} from "./model.ts";
import {preservesVentilation} from "./ventilation-exchange.ts";
import {ventilationDesignDocument} from "./scenarios/79c-ventilation-preview.ts";
import law from "../ventilation-authored-fixture.json" with {type:"json"};
import idfLaw from "../ventilation-idf-fixture.json" with {type:"json"};

const format=(context:Context,value:string)=>command(context,"export-model",[{id:"format",label:/^(File format|Dateiformat)$/u,value,option:true}]);
const family=()=>families().find(row=>row.family==="mechanical_ventilations")!;
async function loaded(context:Context,pressure:number):Promise<boolean>{
 const row=(await counts(context,family(),1))?.value.find(item=>item.key==="64");
 if(!row||!await pick(context,row.key))return false;
 return Boolean(await until(async()=>{const input=await control(context,"entity.fan_delta_pressure_pa.input");return input && Number(await input.inputValue().catch(()=>""))===pressure;},30_000,200));
}
const expected={...law.cases[1]!.record,fan_pressure_rise:317};
export function epjsonFields(text:string):boolean {
 try{const root=JSON.parse(text),objects=root["ZoneVentilation:DesignFlowRate"],vent=objects?.["MechanicalVentilation 64"],daily=root["Schedule:Compact"]?.["Schedule 7"]?.data;
  if(Object.keys(objects??{}).length!==1 || Object.keys(vent??{}).length!==Object.keys(expected).length || !Object.entries(expected).every(([key,value])=>vent[key]===value) || !Array.isArray(daily) || daily.length!==50)return false;
  return daily[0]?.field==="Through: 12/31" && daily[1]?.field==="For: AllDays" && law.native.schedule.every((value,hour)=>daily[2+2*hour]?.field===`Until: ${String(hour+1).padStart(2,"0")}:00` && Number(daily[3+2*hour]?.field)===value);
 }catch{return false;}
}
export function idfFields(text:string):boolean {
 const records=text.split(";").map(record=>record.split(",").map(field=>field.trim()));
 const matches=records.filter(record=>record[0]?.toLowerCase()==="zoneventilation:designflowrate");
 if(matches.length!==1)return false;const fields=matches[0]!;if(fields.length!==idfLaw.fields.length+1)return false;
 return idfLaw.fields.every((name,index)=>{const actual=fields[index+1];const value=name==="name"?"MechanicalVentilation 64":(expected as Record<string,unknown>)[name];return value===undefined?actual==="":typeof value==="number"?actual!==""&&Number(actual)===value:actual===value;});
}
export const scenario:Scenario={id:"ventilation-exchange-draft",title:"Preserve authored mechanical ventilation in EnergyPlus exchange",async run(context){
 if(!context.check("ventilation exchange editor ready",await fresh(context)))return;
 const source=await ventilationDesignDocument();source.model.mechanical_ventilations[0].fan_delta_pressure_pa=317;
 const path=join(mkdtempSync(join(context.out,"vent-exchange-")),"ventilation-source.json");await Bun.write(path,JSON.stringify(source));
 for(const [label,option,inspect] of [["epJSON","EnergyPlus epJSON",epjsonFields],["IDF","EnergyPlus IDF",idfFields]] as const){
  const original=await openFile(context,path);
  if(!context.check(label+" source loaded",!original && await loaded(context,317),original??""))return;
  const exported=await download(context,()=>format(context,option));
  if(!context.check(label+" downloads authored ventilation",exported && inspect(exported.text),exported?.name??"no download"))return;
  const different=await example(context,/bestest[ -]?600\b/iu);
  if(!context.check(label+" clears source before reopen",different!==null && Boolean(await counts(context,family(),0))))return;
  const reopened=await openFile(context,exported!.path);
  if(!context.check(label+" reopens the sentinel ventilation",!reopened && await loaded(context,317),reopened??""))return;
  const native=await download(context,()=>format(context,"JSON"));
  if(!context.check(label+" reopened model retains every authored value and schedule",native && preservesVentilation(source,JSON.parse(native.text)),native?.name??"no JSON export"))return;
 }
}};
