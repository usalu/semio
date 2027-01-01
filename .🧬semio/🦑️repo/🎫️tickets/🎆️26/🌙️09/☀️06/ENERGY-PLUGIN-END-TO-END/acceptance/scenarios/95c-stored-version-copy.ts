/** 🩹️ A malformed current archive offers the real previous checkpoint as a distinct, unchanged-source copy. */
import store from "../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🧬️schema/🔣️.json";
import sample from "../../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🧪️tests/🧫️fixtures/🔣️.json";
import {join} from "node:path";
import {recoveryCheckpoint,type RecoverySnapshot} from "../recovery-copy-checkpoint.ts";
import {recoveryCopyEvidence} from "../recovery-copy-evidence.ts";
import {closeLibrary,currentDocumentId,library} from "../document-library.ts";
import {menu} from "../files.ts";
import {boot,ready,shows,until,type Context,type Scenario} from "../lib.ts";
import {command,families,listed} from "../model.ts";
import {language} from "./90-weather.ts";

import historyContent from "../../readable-history-content.fixture.json";

const first=`Recovery copy ${historyContent.text}`,second="Recovery copy later zone",family=families().find(row=>row.family==="zones")!;
const has=async(c:Context,name:string)=>(await listed(c,family)).some(row=>row.text.includes(name));
const recent=async(c:Context)=>await library(c).isVisible()||await menu(c,"file",/^Recent Documents/u);
const snapshot=(c:Context,document:string,expected?:RecoverySnapshot):Promise<RecoverySnapshot>=>c.page.evaluate(recoveryCheckpoint,{database:store.definitions.Policy.const.name,document,...(expected?{fault:true,expected}:{})});

export const scenario:Scenario={id:"stored-version-copy",title:"A real previous model opens as a separate stored copy",async run(outer){
 const profile=await outer.page.context().browser().newContext({locale:"en-GB",viewport:{width:1600,height:1000}}),page=await profile.newPage();let faulting=false,expectedErrors=0;
 const c:Context={...outer,page,async shot(name){await page.screenshot({path:join(outer.out,`stored-version-copy-${name}.png`)}).catch(()=>{})}};
 page.on("console",(message:any)=>{if(message.type()!=="error")return;const text=message.text();if(faulting&&text.includes("[os-shell] no stored document could be started")&&text.includes("document archive: unsupported or missing version"))expectedErrors++;else outer.errors.push(text)});
 page.on("pageerror",(error:Error)=>outer.errors.push("pageerror "+String(error)));
 const {check}=c;
 try{
  if(!check("fresh candidate boots",await boot(c)!==null&&await language(c,"en")&&await recent(c)))return;
  await library(c).locator("[data-semio-action=\"create\"]").click({timeout:8000});
  if(!check("blank BEM model opens",await shows(c,/No zones yet\. Draw one/u,60000)))return;
  if(!check("blank source is listed",await recent(c)))return;
  const id=(await until(()=>currentDocumentId(c),30000,250))?.value;if(!check("source identity is visible",id)||!id)return;
  const blank=(await until(async()=>{const s=await snapshot(c,id);return s.head.bytes>0?s.head:null},30000,250))?.value;if(!check("blank checkpoint is complete",blank)||!blank)return;
  if(!check("library closes before editing",await closeLibrary(c)))return;
  if(!check("prior BEM zone appears",await command(c,"draw-zone",{...sample.offlineReload.zone,name:first})&&await until(()=>has(c,first),40000,250)))return;
  const prior=(await until(async()=>{const s=await snapshot(c,id);return s.head.revision>blank.revision&&s.head.hash!==blank.hash?s.head:null},30000,250))?.value;if(!check("prior BEM revision is saved",prior)||!prior)return;
  if(!check("first BEM revision reopens with the exact zone name",await boot(c)!==null&&await until(()=>has(c,first),60000,250)))return;
  const proof=await until(async()=>{const s=await snapshot(c,id);return s.proven?.revision===prior.revision&&s.proven.hash===prior.hash&&s.proven.savedAt===prior.savedAt},30000,250);
  if(!check("the first revision is actually proven",proof))return;
  if(!check("later BEM revision is saved",await command(c,"draw-zone",{...sample.offlineReload.offlineZone,name:second})&&await until(()=>has(c,second),40000,250)))return;
  const later=(await until(async()=>{const s=await snapshot(c,id);return s.head.revision>prior.revision&&s.head.hash!==prior.hash&&s.previous?.revision===prior.revision&&s.previous.hash===prior.hash&&s.previous.savedAt===prior.savedAt&&s.previous.bytes===prior.bytes?s:null},30000,250))?.value;
  if(!check("the retained previous checkpoint is exactly the first BEM revision",later)||!later)return;
  const response=await page.goto(new URL("/release.json",c.url).href);if(!check("editor closes before controlled fault",response?.ok()))return;
  const damaged=await snapshot(c,id,later),verified=await snapshot(c,id);
  if(!check("controlled fault preserves prior and proof",JSON.stringify(verified)===JSON.stringify(damaged)&&damaged.head.hash!==later.head.hash&&damaged.head.revision===later.head.revision&&damaged.head.savedAt===later.head.savedAt&&damaged.head.bytes===later.head.bytes))return;
  faulting=true;await page.goto(c.url,{waitUntil:"domcontentloaded"});
  const action=page.getByRole("button",{name:"Open the previous copy",exact:true});
  if(!check("actual startup failure offers previous copy",await action.waitFor({state:"visible",timeout:90000}).then(()=>true,()=>false)))return;
  await Promise.all([page.waitForNavigation({waitUntil:"domcontentloaded",timeout:90000}),action.click({timeout:8000})]);faulting=false;
  if(!check("copied BEM model starts",await ready(c)&&await until(()=>has(c,first),60000,250)&&!await has(c,second)))return;
  if(!check("document library lists the copy",await recent(c)))return;
  const copy=(await until(()=>currentDocumentId(c),30000,250))?.value;if(!check("copy has a new document identity",copy&&copy!==id)||!copy)return;
  const confirmed=(await until(async()=>{const s=await snapshot(c,copy);return s.proven?.revision===1&&s.proven.hash===s.head.hash&&s.proven.savedAt===s.head.savedAt?s:null},30000,250))?.value;
  if(!check("copied first revision is proven after reopening",confirmed)||!confirmed)return;
  const after=await snapshot(c,id);
  check("exact prior bytes copied; source head, prior and references unchanged",recoveryCopyEvidence(damaged,after,confirmed),JSON.stringify({source:id,copy,prior:damaged.previous,head:after.head,copied:confirmed.head}));
  check("injected startup refusal observed",expectedErrors===1,`expected one source load error, saw ${expectedErrors}`);
 }finally{await profile.close()}
}};
