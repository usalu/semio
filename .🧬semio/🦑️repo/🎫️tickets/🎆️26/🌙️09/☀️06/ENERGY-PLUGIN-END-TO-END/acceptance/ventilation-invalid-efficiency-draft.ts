/** 🌬️ Draft: reject invalid fan edits without replacing the retained model. */
import {mkdtempSync} from "node:fs";
import {join} from "node:path";
import {choose, command, download, fresh, language, openFile} from "./files.ts";
import {INSPECTOR, panel, until, type Context, type Scenario} from "./lib.ts";
import {control, counts, families, pick, reveal} from "./model.ts";
import {ventilationDesignDocument} from "./scenarios/79c-ventilation-preview.ts";
import {preservesVentilation} from "./ventilation-exchange.ts";

export const scenario:Scenario={id:"ventilation-invalid-efficiency-draft",title:"Invalid fan efficiency keeps the authored model",async run(context){
 if(!context.check("ventilation editor ready",await fresh(context)))return;
 const source=await ventilationDesignDocument(); source.model.mechanical_ventilations[0].fan_delta_pressure_pa=317;
 const path=join(mkdtempSync(join(context.out,"vent-invalid-")),"source.json");await Bun.write(path,JSON.stringify(source));
 const failure=await openFile(context,path);if(!context.check("valid source submitted",!failure,failure??""))return;
 const family=families().find(row=>row.family==="mechanical_ventilations");if(!context.check("ventilation family available",family))return;
 const row=(await counts(context,family!,1))?.value.find(x=>x.key==="64");if(!context.check("ventilation selected",row&&await pick(context,row.key)))return;
 await panel(context,"inspection"); const units=`[id$="${INSPECTOR}.results.units.select"]`;
 if(!context.check("metric units selected",await reveal(context,units,INSPECTOR)&&await choose(context,units,/^SI \(metric\)$/u)))return;
 if(!context.check("ventilation reselected",await pick(context,row!.key)))return;
 const value=async()=>{const input=await control(context,"entity.fan_total_efficiency.input");return input?Number(await input.inputValue()):NaN;};
 if(!context.check("authored efficiency loaded",await until(async()=>await value()===60,20_000,200)))return;
 const notice=context.page.locator('[data-semio-transient-notice][data-notice-code="energy.ventilation.invalid-fan-efficiency"][role="alert"]');
 const messages={en:"Enter a fan efficiency greater than 0% and at most 100%.",de:"Geben Sie einen Ventilatorwirkungsgrad größer als 0 % und höchstens 100 % ein."};
 try {
  for(const locale of ["en","de"] as const){
   if(!context.check(`${locale} selected`,await language(context,locale)))return;
   if(!context.check(`${locale} ventilation selected`,await pick(context,row!.key)))return;
   for(const edit of [0,101]){
    const input=await control(context,"entity.fan_total_efficiency.input");
    if(!context.check(`${locale} efficiency ${edit} edit available`,input))return;
    await input!.fill(String(edit));await input!.press("Tab");
    const event=await until(async()=>await notice.count()&&await notice.last().isVisible()&&(await notice.last().innerText()).includes(messages[locale]),15_000,150);
    if(!context.check(`${locale} efficiency ${edit} announces refusal`,event,JSON.stringify(await notice.allTextContents())))return;
    if(!context.check(`${locale} refusal is assertive`,await notice.last().getAttribute("aria-live")==="assertive"))return;
    await notice.last().getByRole("button").last().click();
    if(!context.check(`${locale} efficiency ${edit} reselects original`,await pick(context,row!.key)))return;
    if(!context.check(`${locale} efficiency ${edit} restores displayed value`,await until(async()=>await value()===60,15_000,200)))return;
    const saved=await download(context,()=>command(context,"export-model",[{id:"format",label:/^(File format|Dateiformat)$/u,value:"JSON",option:true}]));
    let same=false;try{same=Boolean(saved&&preservesVentilation(source,JSON.parse(saved.text)));}catch{}
    if(!context.check(`${locale} efficiency ${edit} retains authored ventilation`,same,saved?.name??"no JSON export"))return;
   }
  }
 } finally { context.check("English restored",await language(context,"en")); }
}};
