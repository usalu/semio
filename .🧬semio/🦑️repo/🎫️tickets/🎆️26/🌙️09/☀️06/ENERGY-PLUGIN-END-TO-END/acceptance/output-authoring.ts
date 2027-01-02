import {example, INSPECTOR, until, type Context} from "./lib.ts";
import {fresh, language} from "./files.ts";
import {activate, control, counts, deselect, families, listed, open, pick, redo, undo} from "./model.ts";

const find = async (context:Context, text:string) => (await listed(context,families().find(f=>f.family==="output_variables")!)).find(row=>row.text.includes(text));
async function add(context:Context):Promise<boolean>{
 await deselect(context);await open(context,INSPECTOR,"add");
 return activate(context,INSPECTOR,`${INSPECTOR}.add.output_variables`);
}

/** 📝 Exercise same-key cadence authoring and localized exact removal through ordinary controls. */
export async function witnessOutputAuthoring(context:Context):Promise<void>{
 if(!context.check("output authoring: English editor ready",await fresh(context)))return;
 if(!context.check("output authoring: BESTEST model loaded",await example(context,/bestest[ -]?600\b/iu)!==null))return;
 const family=families().find(f=>f.family==="output_variables");
 if(!context.check("output authoring: output family exists",Boolean(family)))return;
 if(!context.check("output authoring: starts empty",Boolean(await counts(context,family!,0))))return;
 if(!context.check("output authoring: add hourly",await add(context) && Boolean(await counts(context,family!,1))))return;
 let row=(await listed(context,family!))[0];
 if(!context.check("output authoring: hourly row is selectable",row && await pick(context,row.key)))return;
 const frequency=await control(context,"entity.reporting_frequency.select");
 if(!context.check("output authoring: cadence control",Boolean(frequency)))return;
 await frequency.click();
 if(!context.check("output authoring: choose daily",await context.page.getByRole("option",{name:"Daily",exact:true}).first().click({timeout:5000}).then(()=>true,()=>false)))return;
 if(!context.check("output authoring: daily edit retained",Boolean(await until(()=>find(context,"· Daily"),15_000,150))))return;
 if(!context.check("output authoring: add second same-key hourly",await add(context) && Boolean(await counts(context,family!,2))))return;
 if(!context.check("output authoring: English titles distinguish cadence",Boolean(await find(context,"· Daily")) && Boolean(await find(context,"· Hourly"))))return;
 if(!context.check("output authoring: switch to German",await language(context,"de")))return;
 if(!context.check("output authoring: German titles distinguish cadence",Boolean(await until(async()=>await find(context,"· Täglich") && await find(context,"· Stündlich"),15_000,150))))return;
 row=await find(context,"· Stündlich");
 if(!context.check("output authoring: select the hourly registration",row && await pick(context,row.key)))return;
 const remove=await control(context,"actions.delete");
 if(!context.check("output authoring: delete is localized",Boolean(remove) && /Löschen/u.test(await remove.innerText().catch(()=>""))))return;
 await remove.click();
 if(!context.check("output authoring: delete retains only daily",Boolean(await counts(context,family!,1)) && Boolean(await find(context,"· Täglich"))))return;
 await undo(context);
 if(!context.check("output authoring: undo restores both",Boolean(await counts(context,family!,2)) && Boolean(await find(context,"· Stündlich"))))return;
 await redo(context);
 context.check("output authoring: redo deletes only hourly",Boolean(await counts(context,family!,1)) && Boolean(await find(context,"· Täglich")) && !await find(context,"· Stündlich"));
 context.check("output authoring: restore English",await language(context,"en"));
}
