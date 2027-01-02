import {readFileSync, writeFileSync} from "node:fs";
import {join} from "node:path";
import {INSPECTOR, panel, shows, until, type Context} from "./lib.ts";
import {annualFromWindow, choose, control, csv, download, energyModel, fresh, openFile, options, results, section, table} from "./files.ts";
import law from "./results-cadence.fixture.json";

type Model = {name: string; zones: {id:number; name:string}[]; run_period: Record<string,unknown>; output_variables: unknown[]; [key:string]:unknown};

/** 🧫 A native model with the same zone and output at two distinct reporting cadences. */
export function cadenceModel(base: Model) {
  if(base.zones.length !== 1 || base.zones[0]?.name !== law.zone || base.zones[0]?.id !== 1) throw Error("unexpected BESTEST zone");
  const model = {...base, name:law.title, run_period:{...base.run_period,start_month:1,start_day:1,end_month:1,end_day:2},output_variables:law.registrations};
  return {schema:"energy.model",model,referencedModel:null,weatherLink:null};
}

/** 📊 Verify distinct headers, complete rows and the daily average of the hourly values. */
export function cadenceCsv(records:string[][]):boolean {
  const [header,...rows]=records.filter(row=>row.length>1);
  if(!header || rows.length!==law.hours) return false;
  const columns=law.csvHeaders.map(name=>header.flatMap((cell,index)=>cell===name?[index]:[]));
  if(columns.some(matches=>matches.length!==1) || columns[0]![0]===columns[1]![0]) return false;
  const [hour,day]=columns.map(matches=>matches[0]!);
  if(!rows.every(row=>[hour!,day!].every(index=>row[index]!==undefined && row[index]!.trim()!=="" && Number.isFinite(Number(row[index]))))) return false;
  return [0,24].every(start=>{const block=rows.slice(start,start+24), daily=Number(block[0]![day!]); return block.every(row=>row[day!]===block[0]![day!]) && Math.abs(block.reduce((sum,row)=>sum+Number(row[hour!]),0)/24-daily)<0.002;});
}

export const cadenceOptions = (offered:string[]):boolean => law.options.every(label=>offered.filter(x=>x===label).length===1);

const literal = (value:string) => new RegExp("^"+value.replace(/[.*+?^${}()|[\]\\]/g,"\\$&")+"$","u");
const surface = (context:Context) => context.page.locator('[data-surface-id*="energy.results.hourly-chart"] [data-chart-readout]').first();

/** 🧭 Exercise the real imported model, short simulation, results controls and CSV download. */
export async function witnessCadence(context:Context):Promise<void> {
  if(!context.check("cadence: editor ready",await fresh(context)))return;
  const base=JSON.parse(readFileSync(energyModel("tests","fixtures","bestest-600","model.json"),"utf8"));
  const file=join(context.out,"cadence-native.json");writeFileSync(file,JSON.stringify(cadenceModel(base)));
  const refusal=await openFile(context,file);
  if(!context.check("cadence: native model opened",!refusal && await shows(context,/Cadence witness/u,30_000),refusal??""))return;
  await panel(context,"inspection");
  if(!context.check("cadence: SI units",await choose(context,`[id$="${INSPECTOR}.results.units.select"]`,/^SI \(metric\)$/u)))return;
  if(!context.check("cadence: two-day simulation completed",await annualFromWindow(context)))return;
  if(!context.check("cadence: hourly results opened",await results(context) && await section(context,/^Hourly values$/u)))return;
  if(!context.check("cadence: selected the authored zone",await choose(context,control("zone.select"),literal(law.zone))))return;
  const offered=await options(context,control("trace.select"));
  if(!context.check("cadence: both distinct traces offered",law.options.every(label=>offered.filter(x=>x===label).length===1),offered.join(" | ")))return;
  if(!context.check("cadence: whole-run span",await choose(context,control("span.select"),/^Whole run$/u)))return;
  for(let i=0;i<law.options.length;i++){
    const selected=await choose(context,control("trace.select"),literal(law.options[i]!));
    const seen=selected && await until(async()=> (await table(context))?.label === law.options[i] && await surface(context).getAttribute("aria-valuemax").catch(()=>null)===String(law.points[i]),15_000,150);
    if(!context.check(`cadence: ${law.options[i]} has ${law.points[i]} chart points`,Boolean(seen)))return;
  }
  const fileOut=await download(context,()=>context.page.locator(control("export.seriesCsv")).first().click({timeout:8000}).then(()=>true,()=>false));
  context.check("cadence: CSV preserves both source cadences",Boolean(fileOut && cadenceCsv(csv(fileOut.text))),fileOut?.name??"no CSV download");
}
