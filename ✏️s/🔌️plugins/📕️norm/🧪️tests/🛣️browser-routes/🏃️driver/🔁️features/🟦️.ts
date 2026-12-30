/** 🔁️ One driver per feature of a Norm route: edit a visible input, infer a named check, export the document and import it into a fresh page, undo and redo.
 * @see ../../🧫️fixtures/🔣️features.json */
import {expect} from "bun:test";
import {readFileSync} from "node:fs";
import type {Locator,Page} from "playwright";
import {NORM_ROUTE_POLICY_V1 as policy} from "../../⚖️verdict/🟦️.ts";
import {openReadyNormShellV1,waitForExampleCommit} from "../🟦️.ts";

export type NormLocale="en"|"de";
export type NormStatus="pass"|"warning"|"fail"|"notApplicable"|"unverifiedBasis";
export type NormFeatureRowV1=Readonly<{id:string;example:string;source:string|null;
 field:Readonly<{path:string;old:number;new:number;factor?:number}>;
 infer:Readonly<{check:string;status:NormStatus;utilisation?:number|null;computed?:number;title?:Readonly<Record<NormLocale,string>>}>|null}>;
export type NormTraceV1=Readonly<{sections:readonly Readonly<{id:string;title:Record<NormLocale,string>;specIds:readonly string[]}>[];items:readonly Readonly<{id:string;realisation:Readonly<{kind:string;checks?:readonly string[]}>}>[]}>;

export const NORM_FEATURES_V1=["open","edit","infer","export","undo"] as const;
export const missingFeaturesV1=(routes:readonly string[],rows:readonly NormFeatureRowV1[]):string[]=>routes.flatMap(id=>{
 const row=rows.find(candidate=>candidate.id===id);
 return NORM_FEATURES_V1.filter(feature=>feature==="infer"?!row?.infer:!row).map(feature=>`${id}:${feature}`);
});

const WORDS={
 en:{properties:"Properties",checks:"Checks",catalogue:"Catalogue",inspection:"Inspection",exportDocument:"Export Document",importDocument:"Import Document…",status:{pass:"Pass",warning:"Warning",fail:"Fail",notApplicable:"Not applicable",unverifiedBasis:"Unverified basis"}},
 de:{properties:"Eigenschaften",checks:"Nachweise",catalogue:"Katalog",inspection:"Inspektion",exportDocument:"Dokument exportieren",importDocument:"Dokument importieren…",status:{pass:"Erfüllt",warning:"Warnung",fail:"Nicht erfüllt",notApplicable:"Nicht anwendbar",unverifiedBasis:"Ungeprüfte Grundlage"}},
} as const;

/** 🔢️ The first number of a displayed text in the locale's notation. */
export function shownNumberV1(locale:NormLocale,text:string):number{
 const found=text.replace(/(?<=\d)[\u00a0\u202f' ](?=\d{3}(?!\d))/gu,"").match(/-?\d+(?:[.,]\d+)*(?:e[+-]?\d+)?/iu)?.[0];
 if(found===undefined)return NaN;
 const [group,decimal]=locale==="de"?[".",","]:[",","."];
 const grouped=found.includes(decimal)?found.indexOf(group)>=0:new RegExp(`^-?[1-9]\\d{0,2}(?:[${group}]\\d{3})+$`,"u").test(found);
 return Number((grouped?found.replaceAll(group,""):found).replace(",","."));
}

/** 📶️ The percentage of a displayed utilisation, or null where the dash says that nothing was compared. */
export function shownRatioV1(locale:NormLocale,text:string):number|null{
 return text.includes("%")?shownNumberV1(locale,text):text.includes("—")?null:NaN;
}

async function reveal(list:Locator,target:Locator):Promise<void>{
 for(let step=0;step<200&&!await target.isVisible();step++){
  const moved=await list.evaluate(node=>{let view=node.parentElement;while(view&&!(view.scrollHeight>view.clientHeight&&/auto|scroll/u.test(getComputedStyle(view).overflowY)))view=view.parentElement;if(!view)return false;const before=view.scrollTop;view.scrollTop+=Math.max(1,Math.floor(view.clientHeight/2));return view.scrollTop>before;});
  if(!moved)break;
 }
 await target.waitFor({timeout:policy.actionWaitMs});
}

async function expand(row:Locator):Promise<void>{
 if(await row.getAttribute("aria-expanded")==="false")await row.click({timeout:policy.actionWaitMs});
}

/** ✏️ The visible control of one document field, with every section above it opened. */
export async function openFieldV1(shell:Locator,locale:NormLocale,path:string):Promise<Locator>{
 const field=shell.locator(`[data-ui-node-key$=${JSON.stringify("norm-inputs."+path)}]`).first();
 const root=shell.locator('[data-slot="tree-section-row"][id$="norm-inputs-root"]').first();
 if(!await field.isVisible()){
  if(!await root.isVisible())await shell.getByText(WORDS[locale].properties,{exact:true}).filter({visible:true}).first().click({timeout:policy.actionWaitMs});
  await root.waitFor({timeout:policy.actionWaitMs});await expand(root);
  const parts=path.split(".");
  for(let depth=1;depth<parts.length;depth++){
   const prefix=parts.slice(0,depth).join("."),collection=prefix.replace(/\[[^\]]*\]$/u,"");
   for(const id of collection===prefix?[prefix]:[collection,prefix]){
    const section=shell.locator(`[data-slot="tree-section-row"][id$=${JSON.stringify("norm-inputs-"+id)}]`).first();
    if(await section.count()){await section.scrollIntoViewIfNeeded({timeout:policy.actionWaitMs});await expand(section);}
   }
  }
 }
 await reveal(root,field);
 return field;
}

const control=(field:Locator)=>field.locator("input,textarea").first();

export async function readFieldV1(shell:Locator,locale:NormLocale,path:string):Promise<number>{
 return shownNumberV1(locale,await control(await openFieldV1(shell,locale,path)).inputValue());
}

export async function writeFieldV1(shell:Locator,locale:NormLocale,path:string,value:number):Promise<void>{
 const input=control(await openFieldV1(shell,locale,path));
 await input.fill(String(value),{timeout:policy.actionWaitMs});await input.press("Enter");
}

export type NormReadingV1=Readonly<{status:string;utilisation:number|null;computed:number}>;

/** 🧷️ The TypeScript twin of the Rust selector rule: a literal fragment, or a qualified id with up to two nonempty `*` spans.
 * @see ../../../../⚖️compliance/🧭️spec-trace/🧪️tests/🔬️unit/🔣️selectors.json */
export function matchesSelectorV1(selector:string,id:string):boolean{
 const parts=selector.split("*");
 if(parts.length===1)return selector!==""&&id.includes(selector);
 const prefix=parts[0]!,suffix=parts.at(-1)!,middle=parts.length===3?parts[1]!:undefined;
 if(prefix===""||parts.length>3||id.length<prefix.length+suffix.length||!id.startsWith(prefix)||!id.endsWith(suffix))return false;
 const span=id.slice(prefix.length,id.length-suffix.length);
 if(middle===undefined)return span!=="";
 const found=span.indexOf(middle,1);
 return middle!==""&&found>0&&found+middle.length<span.length;
}

/** 🧭️ The catalogue rows whose realisation names the check. */
export const tracedV1=(trace:NormTraceV1,check:string):NormTraceV1["items"]=>trace.items.filter(item=>item.realisation.checks?.some(selector=>matchesSelectorV1(selector,check)));

/** 🔎️ Selects one check through the catalogue row that traces it, else through its titled row in the Checks window, and leaves its inspection open. */
export async function selectCheckV1(shell:Locator,locale:NormLocale,trace:NormTraceV1,infer:NonNullable<NormFeatureRowV1["infer"]>):Promise<void>{
 const words=WORDS[locale],check=infer.check,id=shell.locator('[role="treeitem"][id$="/norm-inspection.check.id"]');
 const panel=(name:string)=>shell.getByText(name,{exact:true}).filter({visible:true}).first().click({timeout:policy.actionWaitMs});
 const shown=async()=>await id.isVisible()&&await id.getByText(check,{exact:true}).count()>0;
 const inspects=async(source:string,row:Locator)=>{
  await panel(source);await row.click({timeout:policy.actionWaitMs});await panel(words.inspection);
  await id.waitFor({timeout:policy.actionWaitMs});
  return shown();
 };
 if(await shown())return;
 for(const item of tracedV1(trace,check))for(const section of trace.sections.filter(candidate=>candidate.specIds.includes(item.id))){
  const prefix=`norm-catalogue.table-spec-trace-${section.id}.${item.id}`;
  const clause=shell.locator(`[role="treeitem"][id$=${JSON.stringify(prefix)}]`),heading=shell.locator('[data-slot="tree-section-row"]').filter({hasText:section.title[locale]}).first();
  if(!await clause.isVisible()){
   if(!await heading.isVisible())await panel(words.catalogue);
   await heading.waitFor({timeout:policy.actionWaitMs});await expand(heading);
  }
  await reveal(heading,clause);
  if(await clause.getAttribute("aria-expanded")==="false")await clause.press("Enter",{timeout:policy.actionWaitMs});
  const results=shell.locator(`[role="treeitem"][id*=${JSON.stringify(prefix+".result-")}]`);
  await results.first().waitFor({timeout:policy.actionWaitMs});
  for(let index=0;index<await results.count();index++)if(await inspects(words.catalogue,results.nth(index)))return;
 }
 if(infer.title){
  await panel(words.checks);
  const list=shell.locator('[role="treeitem"][id*="norm-checks-check-"]'),rows=list.filter({hasText:infer.title[locale]});
  await list.first().waitFor({timeout:policy.actionWaitMs});
  await reveal(list.first(),rows.first());
  for(let index=0;index<await rows.count();index++)if(await inspects(words.checks,rows.nth(index)))return;
 }
 throw new Error(`${check} is reachable neither through the catalogue nor through the Checks window`);
}

export async function readCheckV1(shell:Locator,locale:NormLocale,trace:NormTraceV1,infer:NonNullable<NormFeatureRowV1["infer"]>):Promise<NormReadingV1>{
 await selectCheckV1(shell,locale,trace,infer);
 const text=(name:string)=>shell.locator(`[role="treeitem"][id$="/norm-inspection.check.${name}"]`).innerText({timeout:policy.actionWaitMs});
 const status=(await text("status")).replace(/\s+/gu," "),labels=Object.values(WORDS[locale].status).filter(label=>status.includes(label)).sort((left,right)=>right.length-left.length);
 const value=async(name:string)=>shownNumberV1(locale,(await text(name)).replace(/^\D*?(?=-?\d)/u,""));
 return{status:labels[0]??status,utilisation:shownRatioV1(locale,await text("utilization")),computed:await value("computed")};
}

/** ⚖️ Whether a reading is the result the edit must produce. */
export function inferredV1(locale:NormLocale,infer:NonNullable<NormFeatureRowV1["infer"]>,reading:NormReadingV1):boolean{
 return reading.status===WORDS[locale].status[infer.status]
  &&(infer.utilisation===undefined||(infer.utilisation===null||reading.utilisation===null?infer.utilisation===reading.utilisation:Math.abs(reading.utilisation-100*infer.utilisation)<=Math.max(.6,infer.utilisation*.6)))
  &&(infer.computed===undefined||Math.abs(reading.computed-infer.computed)<=2e-3*Math.max(1,Math.abs(infer.computed)));
}

async function settle<T>(read:()=>Promise<T>,done:(value:T)=>boolean,label:string):Promise<T>{
 const until=Date.now()+policy.actionWaitMs;
 for(;;){
  const value=await read().catch(cause=>cause as Error);
  if(!(value instanceof Error)&&done(value as T))return value as T;
  if(Date.now()>until)throw new Error(`${label} did not settle: ${value instanceof Error?value.message:JSON.stringify(value)}`);
  await Bun.sleep(250);
 }
}

async function runCommand(page:Page,label:string):Promise<void>{
 await page.keyboard.press("ControlOrMeta+p");
 const search=page.locator('[id="ui.search.input"]');
 await search.waitFor({timeout:policy.actionWaitMs});await search.fill(label);
 await page.getByRole("option").filter({hasText:label}).first().click({timeout:policy.actionWaitMs});
}

/** 📤️ Runs the shell's Export Document command and returns the downloaded archive. */
export async function exportDocumentV1(page:Page,locale:NormLocale):Promise<Uint8Array>{
 const downloading=page.waitForEvent("download",{timeout:policy.actionWaitMs});
 await runCommand(page,WORDS[locale].exportDocument);
 const download=await downloading;
 expect(download.suggestedFilename()).toEndWith(".semio-archive");
 return readFileSync(await download.path());
}

/** 📥️ Runs the shell's Import Document command with an exported archive. */
export async function importDocumentV1(page:Page,locale:NormLocale,archive:Uint8Array):Promise<void>{
 const choosing=page.waitForEvent("filechooser",{timeout:policy.actionWaitMs});
 await runCommand(page,WORDS[locale].importDocument);
 await(await choosing).setFiles({name:"route.semio-archive",mimeType:"application/octet-stream",buffer:Buffer.from(archive)},{timeout:policy.actionWaitMs});
}

async function openExample(page:Page,origin:string,row:NormFeatureRowV1):Promise<Locator>{
 const shell=await openReadyNormShellV1(page,origin,row.id);
 const skip=shell.locator('[id="ui.introduction.skip"]');
 if(await skip.isVisible())await skip.click({timeout:policy.actionWaitMs});
 const selector=`[data-layered-pane="${row.id}"] [id="playground.navbar.fixture"]`,picker=page.locator(selector),previous=Number(await picker.getAttribute("data-example-commit-sequence")??0);
 await picker.click({timeout:policy.actionWaitMs});
 await page.getByRole("option").and(page.locator(`[data-value="${row.example}"]`)).click({timeout:policy.actionWaitMs});
 await waitForExampleCommit(page,selector,row.example,previous);
 return shell;
}

/** 🎯️ Opens the route's example and proves edit, infer, export, undo and redo on one field. The export is proven by the app reading it: a fresh page imports the archive and shows the edited value and result. */
export async function proveNormFeaturesV1(open:()=>Promise<Page>,origin:string,locale:NormLocale,row:NormFeatureRowV1,trace:NormTraceV1):Promise<void>{
 const page=await open(),shell=await openExample(page,origin,row),{field,infer}=row;
 const read=()=>readFieldV1(shell,locale,field.path),shownOld=await read();
 const factor=field.old===0?field.factor!:shownOld/field.old;
 expect(Math.abs(Math.log10(factor)-Math.round(Math.log10(factor))),`${row.id} shows ${shownOld} for ${field.old}`).toBeLessThan(1e-6);
 const typed=Number((field.new*factor).toPrecision(12));
 const holds=(value:number)=>(shown:number)=>Math.abs(shown-value)<=1e-9*Math.max(1,Math.abs(value));
 const check=()=>readCheckV1(shell,locale,trace,infer!);
 const before=infer?await check():undefined;
 const edited=(reading:NormReadingV1)=>inferredV1(locale,infer!,reading);
 if(infer)expect(edited(before!),`${row.id} already shows the edited result`).toBe(false);

 await writeFieldV1(shell,locale,field.path,typed);
 await settle(read,holds(typed),`${row.id} edit`);
 if(infer)await settle(check,edited,`${row.id} infer`);

 const archive=await exportDocumentV1(page,locale),fresh=await open(),imported=await openExample(fresh,origin,row),reread=()=>readFieldV1(imported,locale,field.path);
 expect(holds(shownOld)(await reread()),`${row.id} fresh page`).toBe(true);
 await importDocumentV1(fresh,locale,archive);
 await settle(reread,holds(typed),`${row.id} export`);
 if(infer)await settle(()=>readCheckV1(imported,locale,trace,infer),edited,`${row.id} export check`);
 await fresh.close();
 await page.bringToFront();

 const chord=async(keys:string,value:number,result:(reading:NormReadingV1)=>boolean,label:string)=>{
  await shell.locator('[data-slot="tree-section-row"]').filter({visible:true}).first().focus();
  await page.keyboard.press(keys);
  await settle(read,holds(value),`${row.id} ${label}`);
  if(infer)await settle(check,result,`${row.id} ${label} check`);
 };
 await chord("ControlOrMeta+z",shownOld,reading=>JSON.stringify(reading)===JSON.stringify(before),"undo");
 await chord("ControlOrMeta+Shift+z",typed,edited,"redo");
}
