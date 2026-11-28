/** 🧮️ The interaction matrix without a browser: the schema admits only role targets with a stable schema id and/or a label reference into the product catalogue (Ajv and the in-repo validator agree, selector fields and spelled labels are refused), a renamed label follows its catalogue, a row runs its steps in order and stops at the first failing one with an English and German reason, and expectations poll until they hold. */
import Ajv2020 from "ajv/dist/2020.js";
import {describe,expect,test} from "bun:test";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {describeAccessibleTargetV1,type AccessibleTargetV1} from "../../♿️accessible/🟦️.ts";
import {admitMatrixLabelsV1,localizeTargetV1,mountMatrixV1,parseMatrixV1,runMatrixRowV1,type MatrixObservedV1,type MatrixPageV1,type MatrixRunV1,type MatrixV1} from "../🟦️.ts";
import schemaLabels from "../../🏷️labels/🧬️schema/🔣️.json" with {type:"json"};
import type {LabelCataloguesV1,LabelLanguageV1} from "../../🏷️labels/🟦️.ts";

const name=(en:string,de:string)=>({en,de});
const texts={design:name("Design","Entwurf"),try:name("Try","Testen"),name:name("Name","Name"),next:name("Next","Weiter"),submit:name("Submit","Absenden"),saved:name("Saved","Gespeichert"),savedText:name("Your response was saved.","Ihre Antwort wurde gespeichert.")};
const catalogue=(tree:Record<string,Record<LabelLanguageV1,string>>):LabelCataloguesV1=>({forms:()=>tree});
const run=(language:LabelLanguageV1,tree=texts):MatrixRunV1=>({language,labels:catalogue(tree)});
const matrix=(extra:object={}):MatrixV1=>parseMatrixV1({$schema:"x",version:1,app:"forms",mount:{phases:[{id:"landmarks",budgetMs:500}],landmarks:[{role:"region",name:"forms:design"}]},rows:[{id:"submit",description:name("Submit a response","Eine Antwort absenden"),budgetMs:400,steps:[{do:"fill",target:{role:"textbox",name:"forms:name"},text:name("Ada","Ada")},{do:"click",target:{role:"button",id:"forms-try.submit",name:"forms:submit"}},{do:"expect",target:{role:"status",name:"forms:saved"},state:{text:"forms:savedText"}}]}],...extra});

/** 🧪️ A page whose elements are rows of role, name and state; `later` elements appear after a delay. */
function fakePage(elements:{role:string;name:string;id?:string;text?:string;appearsAfterMs?:number}[],faults:string[]=[]):MatrixPageV1&{log:string[]}{
 const started=Date.now(),log:string[]=[];
 const visible=(target:AccessibleTargetV1)=>elements.filter(row=>row.role===target.role&&(target.id===undefined||row.id===target.id)&&(target.name===undefined||row.name===target.name)&&Date.now()-started>=(row.appearsAfterMs??0));
 return{
  log,
  async goto(){},
  async count(target){return visible(target).length;},
  async act(target,action){log.push(`${action.kind} ${describeAccessibleTargetV1(target)}`);},
  async read(target):Promise<MatrixObservedV1>{const row=visible(target)[0]!;return{pressed:null,selected:null,expanded:null,checked:null,disabled:false,busy:null,value:"",text:row.text??""};},
  async probe(){return undefined as never;},
  faults:()=>faults,
  async close(){},
 };
}

describe("matrix schema",()=>{
 const ajv=new Ajv2020({strict:false}).compile({...schema,$ref:"#/definitions/Matrix"});
 test("a role-and-name matrix is admitted by both validators",()=>{
  const value=matrix();
  expect(ajv(value)).toBe(true);
  expect(localizeTargetV1({role:"button",name:"forms:next",within:{role:"region",name:"forms:try"}},run("de"))).toEqual({role:"button",name:"Weiter",within:{role:"region",name:"Testen"}});
  expect(localizeTargetV1({role:"button",id:"forms-try.next"},run("de"))).toEqual({role:"button",id:"forms-try.next"});
  expect(admitMatrixLabelsV1(value,catalogue(texts))["forms:submit"]).toEqual(texts.submit);
 });
 for(const [label,mutate] of [
  ["a CSS selector field",(value:any)=>{value.rows[0].steps[1].target.selector="#submit";}],
  ["an XPath field",(value:any)=>{value.rows[0].steps[1].target.xpath="//button";}],
  ["a spelled bilingual label",(value:any)=>{value.rows[0].steps[1].target.name={en:"Submit",de:"Absenden"};}],
  ["a spelled label string",(value:any)=>{value.rows[0].steps[1].target.name="Submit";}],
  ["a spelled expected text",(value:any)=>{value.rows[0].steps[2].state.text=name("Saved","Gespeichert");}],
  ["a target with neither id nor label",(value:any)=>{value.rows[0].steps[1].target={role:"button"};}],
  ["an unknown step",(value:any)=>{value.rows[0].steps[0]={do:"hover",target:value.rows[0].steps[0].target};}],
  ["a role with a selector character",(value:any)=>{value.rows[0].steps[1].target.role="button[type]";}],
 ] as const)test(`refuses ${label} in Ajv and in-repo`,()=>{
  const value=structuredClone(matrix()) as any;mutate(value);
  expect(ajv(value)).toBe(false);
  expect(()=>parseMatrixV1(value)).toThrow("Invalid interaction matrix");
 });
 test("refuses duplicate row ids",()=>{
  const value=structuredClone(matrix()) as any;value.rows.push(value.rows[0]);
  expect(()=>parseMatrixV1(value)).toThrow("duplicate row id");
 });
 test("the label pattern is the one of the label schema",()=>{expect((schema.definitions as any).Label).toEqual(schemaLabels.definitions.Reference);});
 test("a stale label reference refuses the whole matrix before any browser starts",()=>{
  const {saved:_,...stale}=texts;
  expect(()=>admitMatrixLabelsV1(matrix(),catalogue(stale as never))).toThrow("forms:saved");
 });
});

describe("matrix rows",()=>{
 test("a row runs every step in order in German and passes",async()=>{
  const page=fakePage([{role:"textbox",name:"Name"},{role:"button",id:"forms-try.submit",name:"Absenden"},{role:"status",name:"Gespeichert",text:"Ihre Antwort wurde gespeichert.",appearsAfterMs:120}]);
  const receipt=await runMatrixRowV1(matrix(),"submit",run("de"),page);
  expect(receipt.passed).toBe(true);
  expect(page.log).toEqual(['fill textbox "Name"','click button [forms-try.submit] "Absenden"']);
 });
 test("the first missing element ends the row with the step and target in English and German",async()=>{
  const page=fakePage([{role:"textbox",name:"Name"}]);
  const receipt=await runMatrixRowV1(matrix(),"submit",run("en"),page);
  expect(receipt.phases.map(row=>row.status)).toEqual(["passed","failed","skipped"]);
  expect(receipt.failure).toMatchObject({phase:"step-2-click",code:"deadline"});
  expect(receipt.failure?.en).toEndWith('no visible element is button [forms-try.submit] "Submit"');
  expect(receipt.failure?.de).toEndWith('kein sichtbares Element ist button [forms-try.submit] "Submit"');
  expect(page.log).toEqual(['fill textbox "Name"']);
 });
 test("a wrong state names the actual and expected values",async()=>{
  const page=fakePage([{role:"textbox",name:"Name"},{role:"button",id:"forms-try.submit",name:"Submit"},{role:"status",name:"Saved",text:"Error"}]);
  const receipt=await runMatrixRowV1(matrix(),"submit",run("en"),page);
  expect(receipt.failure?.phase).toBe("step-3-expect");
  expect(receipt.failure?.en).toContain('status "Saved" has {"text":"Error"}, expected {"text":"Your response was saved."}');
 });
 test("a label renamed in the catalogue and in the product keeps the row green in both languages",async()=>{
  const renamed={...texts,submit:name("Send","Abschicken")};
  for(const language of ["en","de"] as const){
   const page=fakePage([{role:"textbox",name:"Name"},{role:"button",id:"forms-try.submit",name:renamed.submit[language]},{role:"status",name:texts.saved[language],text:texts.savedText[language]}]);
   expect((await runMatrixRowV1(matrix(),"submit",run(language,renamed),page)).passed).toBe(true);
  }
 });
 test("a product label that drifted from its catalogue is caught on the stable id",async()=>{
  const page=fakePage([{role:"textbox",name:"Name"},{role:"button",id:"forms-try.submit",name:"Abschicken"}]);
  const receipt=await runMatrixRowV1(matrix(),"submit",run("de"),page);
  expect(receipt.failure?.de).toEndWith('kein sichtbares Element ist button [forms-try.submit] "Absenden"');
 });
 test("page faults refuse the step at once",async()=>{
  const receipt=await runMatrixRowV1(matrix(),"submit",run("en"),fakePage([{role:"textbox",name:"Name"}],["pageerror boom"]));
  expect(receipt.failure).toMatchObject({phase:"step-1-fill"});
  expect(receipt.failure?.de).toContain("die Seite meldete Fehler: pageerror boom");
 });
 test("the mount requires every landmark by role and name",async()=>{
  expect((await mountMatrixV1(matrix(),run("de"),fakePage([{role:"region",name:"Entwurf"}]),{})).passed).toBe(true);
  const failed=await mountMatrixV1(matrix(),run("en"),fakePage([{role:"region",name:"Entwurf"}]),{});
  expect(failed.failure).toMatchObject({phase:"landmarks",code:"deadline"});
  expect(failed.failure?.en).toEndWith('last: no visible element is region "Design"');
  expect(failed.failure?.de).toEndWith('zuletzt: kein sichtbares Element ist region "Design"');
 });
});
