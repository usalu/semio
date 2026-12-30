/** 🌬️ Imports a two-zone central system, inspects localized units and checks purchased annual energy. */
import {join} from "node:path";
import {ABORTED,COMPLETE,INSPECTOR,MOD,fill,panel,start,until,weather,type Context,type Scenario} from "../lib.ts";
import {choose,fresh,language,openFile,results,section,table} from "../files.ts";
import {ANY,families,listed,pick,reveal} from "../model.ts";

const LOOP="Central air acceptance loop";
const field=(name:string)=>`[id$="${INSPECTOR}.air-design.${name}"]`;
const read=async(context:Context,name:string)=>{const row=await reveal(context,field(name),INSPECTOR);return row?await row.innerText().catch(()=>""):"";};
const heading=async(context:Context)=>{const row=await reveal(context,`[id$="${INSPECTOR}.air-design"]`,INSPECTOR);return row?await row.innerText().catch(()=>""):"";};
const units=async(context:Context,option:RegExp)=>{await panel(context,"inspection");const selector=`[id$="${INSPECTOR}.results.units.select"]`;return Boolean(await reveal(context,selector,INSPECTOR))&&choose(context,selector,option);};
const number=(value:string|undefined)=>Number((value??"").replace(",","."));
const pressureIs=async(context:Context,value:number)=>{
 const row=await read(context,"pressure");
 const pressure=row.match(/(?:^|\s)(-?\d+(?:\.\d+)?)(?=$|\s)/u)?.[1];
 return /\bPa\b/u.test(row)&&Number(pressure)===value;
};

async function annual(context:Context):Promise<boolean>{
 const tab=context.page.locator('[data-slot="mode-dock-tab"][data-window-id="energy.simulation"] [role="tab"]').or(context.page.getByRole("tab",{name:/^(Energy simulation|Simulation|Energiesimulation)$/u})).first();
 if(!await tab.click({timeout:10_000}).then(()=>true,()=>false))return false;
 if(!context.check("Denver weather selected",await weather(context)))return false;
 const identity=context.page.locator('[id$="energy-run"]').first(),region=context.page.locator('[id$="energy-simulation-live-region"]').first();
 const run=()=>identity.innerText({timeout:500}).catch(()=>"");const previous=await run();await start(context);
 const began=await until(async()=>{const current=await run();return current&&current!==previous?current:null;},30_000,100);
 if(!began)return false;
 const finished=await until(async()=>{if(await run()!==began.value)return null;const state=await region.innerText({timeout:500}).catch(()=>"");return COMPLETE.test(state)?"complete":ABORTED.test(state)?"aborted":null;},600_000,500);
 return finished?.value==="complete";
}

export const scenario:Scenario={id:"central-air",title:"Two-zone central-air editing, bilingual preview and annual meters",async run(context){
 if(!context.check("editor ready",await fresh(context)))return;
 const path=join(ANY,"🧪️tests/🧫️fixtures/🌬️central-air/🔣️.json");const refused=await openFile(context,path);
 if(!context.check("central-air fixture accepted",!refused,refused??""))return;
 const family=families().find(value=>value.family==="air_loops");if(!context.check("air-loop catalogue exists",family))return;
 const found=await until(async()=>{const entries=await listed(context,family!);return entries.find(row=>row.text.includes(LOOP))??null;},60_000,500);
 if(!context.check("imported loop is listed",found?.value,LOOP))return;
 if(!context.check("air loop selected",await pick(context,found!.value.key)))return;
 if(!context.check("SI display selected",await units(context,/^SI \(metric\)$/u)))return;
 if(!context.check("loop reselected after SI",await pick(context,found!.value.key)))return;
 const english=await heading(context);context.check("English central-air preview",/Central air design/u.test(english),english);
 const coverage=await reveal(context,`[id$="${INSPECTOR}.coverage.family"]`,INSPECTOR);
 const englishCoverage=await coverage?.innerText().catch(()=>"")??"";
 context.check("English simulation approximation is disclosed",/Only partly used by the simulation/u.test(englishCoverage),englishCoverage);
 const minimum=await read(context,"minimum"),pressure=await read(context,"pressure"),heating=await read(context,"heating"),terminal=await read(context,"terminal.1");
 context.check("SI temperatures and fan pressure",/13(?:\.0)?\b/u.test(minimum)&&/°C/u.test(minimum)&&/600(?:\.0)?\b/u.test(pressure)&&/Pa/u.test(pressure),`${minimum} | ${pressure}`);
 context.check("coil and terminal preview",/Natural gas/u.test(heating)&&/0\.2/u.test(terminal)&&/Reheat/u.test(terminal),`${heating} | ${terminal}`);
 if(context.check("IP display selected",await units(context,/^IP \(inch-pound\)$/u))){
  if(!context.check("loop reselected after IP",await pick(context,found!.value.key)))return;
  const ipMinimum=await read(context,"minimum"),ipPressure=await read(context,"pressure");
  context.check("IP temperatures and pressure",/55\.4\b/u.test(ipMinimum)&&/°F/u.test(ipMinimum)&&/2\.4\d*/u.test(ipPressure)&&/inH/u.test(ipPressure),`${ipMinimum} | ${ipPressure}`);
 }
 if(context.check("German selected",await language(context,"de"))){
  if(!context.check("loop reselected in German",await pick(context,found!.value.key)))return;
  const german=await heading(context);context.check("German central-air preview",/Zentrales Lüftungssystem/u.test(german),german);
  const coverage=await reveal(context,`[id$="${INSPECTOR}.coverage.family"]`,INSPECTOR);
  const germanCoverage=await coverage?.innerText().catch(()=>"")??"";
  context.check("German simulation approximation is disclosed",/Von der Simulation nur teilweise verwendet/u.test(germanCoverage),germanCoverage);
  const germanMin=await read(context,"minimum"),germanHeat=await read(context,"heating"),germanTerminal=await read(context,"terminal.1");
  context.check("German labels and reheat",/Minimale Zulufttemperatur/u.test(germanMin)&&/Heizregister/u.test(germanHeat)&&/Erdgas/u.test(germanHeat)&&/Nacherwärmung/u.test(germanTerminal),`${germanMin} | ${germanHeat} | ${germanTerminal}`);
 }
 if(!context.check("SI display restored",await units(context,/^SI \(metrisch\)$/u)))return;
 if(!context.check("English restored",await language(context,"en")))return;
 if(!context.check("loop selected for editing",await pick(context,found!.value.key)))return;
 const input="air-design.edit.pressure.input";
 const control=await reveal(context,`[id$="${input}"]`,INSPECTOR);
 const edited=control&&await fill(context,input,"800")&&await until(()=>pressureIs(context,800),15_000,100);
 if(!context.check("fan pressure edit reaches the preview",edited))return;
 await context.page.keyboard.press(MOD+"+z");
 const undone=await until(()=>pressureIs(context,600),15_000,100);
 if(!context.check("undo restores the original fan pressure",undone))return;
 await context.page.keyboard.press(MOD+"+Shift+z");
 const redone=await until(()=>pressureIs(context,800),15_000,100);
 if(!context.check("redo reapplies the fan pressure",redone))return;
 await context.shot("preview");
 if(!context.check("annual simulation completes",await annual(context)))return;
 if(!context.check("results window opens",await results(context))||!context.check("annual summary opens",await section(context,/^Annual summary$/u)))return;
 const summary=await table(context);const fan=summary?.rows.find(row=>/^Fans\b/u.test(row[0]??""));const gas=summary?.rows.find(row=>/^Consumption: Natural gas\b/u.test(row[0]??""));
 context.check("purchased fan meter is nonzero",number(fan?.[1])>0,fan?.join(" | ")??"no fan meter");
 context.check("purchased heating fuel meter is nonzero",number(gas?.[1])>0,gas?.join(" | ")??"no gas meter");
 await context.shot("annual-meters");
}};
