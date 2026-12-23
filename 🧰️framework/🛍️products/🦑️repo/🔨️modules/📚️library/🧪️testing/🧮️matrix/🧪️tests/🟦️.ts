/** 🧮️ The interaction matrix without a browser: the schema admits only role targets with a stable schema id, a row key and/or a label reference into the product catalogue (Ajv and the in-repo validator agree, selector fields and spelled labels are refused), a renamed label follows its catalogue, a row runs its steps in order and stops at the first failing one with an English and German reason, and expectations poll until they hold. */
import Ajv2020 from "ajv/dist/2020.js";
import {describe,expect,test} from "bun:test";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {describeAccessibleTargetV1,type AccessibleTargetV1} from "../../♿️accessible/🟦️.ts";
import {admitMatrixLabelsV1,localizeTargetV1,mountMatrixV1,parseMatrixV1,runMatrixRowV1,type MatrixObservedV1,type MatrixPageV1,type MatrixRunV1,type MatrixV1} from "../🟦️.ts";
import schemaLabels from "../../🏷️labels/🧬️schema/🔣️.json" with {type:"json"};
import {MOUNT_POLICY_V1} from "../../🏔️mount/🟦️.ts";
import type {LabelCataloguesV1,LabelLanguageV1} from "../../🏷️labels/🟦️.ts";

const name=(en:string,de:string)=>({en,de});
const texts={design:name("Design","Entwurf"),try:name("Try","Testen"),name:name("Name","Name"),next:name("Next","Weiter"),submit:name("Submit","Absenden"),saved:name("Saved","Gespeichert"),savedText:name("Your response was saved.","Ihre Antwort wurde gespeichert.")};
const catalogue=(tree:Record<string,Record<LabelLanguageV1,string>>):LabelCataloguesV1=>({forms:()=>tree});
const run=(language:LabelLanguageV1,tree=texts):MatrixRunV1=>({language,labels:catalogue(tree)});
const matrix=(extra:object={}):MatrixV1=>parseMatrixV1({$schema:"x",version:1,app:"forms",mount:{phases:[{id:"landmarks",budgetMs:500}],landmarks:[{role:"region",name:"forms:design"}]},rows:[{id:"submit",description:name("Submit a response","Eine Antwort absenden"),budgetMs:400,steps:[{do:"fill",target:{role:"textbox",name:"forms:name"},text:name("Ada","Ada")},{do:"click",target:{role:"button",id:"forms-try.submit",name:"forms:submit"}},{do:"expect",target:{role:"status",name:"forms:saved"},state:{text:"forms:savedText"}}]}],...extra});

/** 🧪️ A page whose elements are rows of role, name and state; `later` elements appear after a delay. */
function fakePage(elements:{role:string;name:string;id?:string;rowKey?:string;text?:string;appearsAfterMs?:number}[],faults:string[]=[],file:{filename:string;bytes:number}={filename:"export.stl",bytes:2048}):MatrixPageV1&{log:string[]}{
 const started=Date.now(),log:string[]=[];
 const visible=(target:AccessibleTargetV1)=>elements.filter(row=>row.role===target.role&&(target.id===undefined||row.id===target.id)&&(target.rowKey===undefined||row.rowKey===target.rowKey)&&(target.name===undefined||(target.exact===false?row.name.toLowerCase().includes(target.name.toLowerCase()):row.name===target.name))&&(target.pattern===undefined||new RegExp(target.pattern,"u").test(row.name))&&Date.now()-started>=(row.appearsAfterMs??0));
 return{
  log,
  async goto(){},
  async count(target){return visible(target).length;},
  async act(target,action){log.push(`${action.kind} ${describeAccessibleTargetV1(target)}`);},
  async read(target):Promise<MatrixObservedV1>{const row=visible(target)[0]!;return{pressed:null,selected:null,expanded:null,checked:null,disabled:false,busy:null,value:"",text:row.text??""};},
  async download(target,key){log.push(`download ${key} ${describeAccessibleTargetV1(target)}`);return file;},
  async upload(target,key,given){log.push(`upload ${key} ${describeAccessibleTargetV1(target)} ${given.filename} ${given.content.length}`);},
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
  ["a download without an extension",(value:any)=>{value.rows[0].steps[1]={do:"download",target:value.rows[0].steps[1].target,key:"Control+s"};}],
  ["a download extension with a path character",(value:any)=>{value.rows[0].steps[1]={do:"download",target:value.rows[0].steps[1].target,key:"Control+s",extension:"/etc"};}],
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

describe("matrix pattern targets",()=>{
 const ajv=new Ajv2020({strict:false}).compile({...schema,$ref:"#/definitions/Matrix"});
 const node={role:"treeitem",name:"forms:saved",exact:false,pattern:"^(?:Inset|amount)\\b"};
 const picked=(extra:object={})=>matrix({rows:[{id:"pick",description:name("Pick a node","Einen Knoten wählen"),budgetMs:400,steps:[{do:"click",target:node}],...extra}]});
 test("a pattern with a catalogue name is admitted by both validators and localizes the name only",()=>{
  expect(ajv(picked())).toBe(true);
  expect(localizeTargetV1(node,run("de"))).toEqual({role:"treeitem",name:"Gespeichert",exact:false,pattern:"^(?:Inset|amount)\\b"});
  expect(admitMatrixLabelsV1(picked(),catalogue(texts))["forms:saved"]).toEqual(texts.saved);
 });
 test("a pattern alone is a target, an empty or oversized pattern is refused",()=>{
  const alone=structuredClone(picked()) as any;alone.rows[0].steps[0].target={role:"treeitem",pattern:"^Inset"};
  expect(ajv(alone)).toBe(true);
  for(const pattern of ["","x".repeat(129)]){const value=structuredClone(alone);value.rows[0].steps[0].target.pattern=pattern;expect(ajv(value)).toBe(false);expect(()=>parseMatrixV1(value)).toThrow("Invalid interaction matrix");}
 });
 test("a pattern that is no regular expression refuses the matrix",()=>{
  const value=structuredClone(picked()) as any;value.rows[0].steps[0].target.pattern="(";
  expect(()=>parseMatrixV1(value)).toThrow("invalid pattern (");
 });
 test("a row runs at most as many steps as a mount plan has phases",async()=>{
  const value=structuredClone(picked()) as any;
  value.rows[0].budgetMs=250;
  expect(schema.definitions.Policy.const.maximumSteps).toBe(MOUNT_POLICY_V1.maximumPhases);
  value.rows[0].steps=Array.from({length:MOUNT_POLICY_V1.maximumPhases},()=>value.rows[0].steps[0]);
  expect(ajv(value)).toBe(true);
  const page=fakePage([{role:"treeitem",name:"amount Saved"}]);
  expect((await runMatrixRowV1(parseMatrixV1(value),"pick",run("en"),page)).passed).toBe(true);
  expect(page.log).toHaveLength(MOUNT_POLICY_V1.maximumPhases);
  value.rows[0].steps.push(value.rows[0].steps[0]);
  expect(ajv(value)).toBe(false);
  expect(()=>parseMatrixV1(value)).toThrow("Invalid interaction matrix");
 });
 test("a row whose steps exceed the mount budget is refused with the row",()=>{
  const value=structuredClone(picked()) as any;
  value.rows[0].budgetMs=5000;value.rows[0].steps=Array.from({length:13},()=>value.rows[0].steps[0]);
  expect(()=>parseMatrixV1(value)).toThrow("row pick needs 65000 ms of 60000 ms");
 });
 test("a click finds the one node whose name contains the status and matches the pattern",async()=>{
  const page=fakePage([{role:"treeitem",name:"amount Gespeichert"},{role:"treeitem",name:"other Gespeichert"},{role:"treeitem",name:"amount Eingang"}]);
  expect((await runMatrixRowV1(picked(),"pick",run("de"),page)).passed).toBe(true);
  expect(page.log).toEqual(['click treeitem "Gespeichert" (contains) /^(?:Inset|amount)\\b/']);
 });
 test("two nodes matching the pattern refuse the step as ambiguous",async()=>{
  const receipt=await runMatrixRowV1(picked(),"pick",run("de"),fakePage([{role:"treeitem",name:"amount Gespeichert"},{role:"treeitem",name:"Inset Gespeichert"}]));
  expect(receipt.failure?.de).toContain("2 sichtbare Elemente sind treeitem");
 });
});

describe("matrix row key targets",()=>{
 const ajv=new Ajv2020({strict:false}).compile({...schema,$ref:"#/definitions/Matrix"});
 const picked=(target:object)=>({...matrix(),rows:[{id:"pick",description:name("Pick a row","Eine Zeile wählen"),budgetMs:400,steps:[{do:"click",target}]}]}) as MatrixV1;
 test("a row key alone is a target, keeps its spaces and slashes and is not localized",()=>{
  for(const rowKey of ["procedural-play-catalogue.brep/Primitives 3D","procedural-play-catalogue.neuron.brep.prim3d.box","n:size"]){
   const target={role:"treeitem",rowKey};
   expect(ajv(picked(target))).toBe(true);
   expect(()=>parseMatrixV1(picked(target))).not.toThrow();
   for(const language of ["en","de"] as const)expect(localizeTargetV1(target,run(language))).toEqual(target);
  }
 });
 test("an empty, padded, multi-line or oversized row key is refused by both validators",()=>{
  for(const rowKey of [""," n:size","n:size ","n:\nsize","x".repeat(257)]){
   const value=picked({role:"treeitem",rowKey});
   expect(ajv(value),JSON.stringify(rowKey)).toBe(false);
   expect(()=>parseMatrixV1(value)).toThrow("Invalid interaction matrix");
  }
 });
 test("a click finds the one row of the key, whatever it is named",async()=>{
  const page=fakePage([{role:"treeitem",name:"Quader",rowKey:"catalogue.box"},{role:"treeitem",name:"Quader",rowKey:"catalogue.box.open"}]);
  expect((await runMatrixRowV1(parseMatrixV1(picked({role:"treeitem",rowKey:"catalogue.box"})),"pick",run("de"),page)).passed).toBe(true);
  expect(page.log).toEqual(["click treeitem {catalogue.box}"]);
 });
});

describe("matrix verification steps",()=>{
 const value=()=>({ ...matrix(), rows:[{id:"paint",description:name("Paint preview","Vorschau zeichnen"),budgetMs:350,steps:[{do:"verify",id:"painted-preview"}]}] });
 const ajv=new Ajv2020({strict:false}).compile({...schema,$ref:"#/definitions/Matrix"});
 test("a named verifier is admitted by both validators; inline code is refused",()=>{
  expect(ajv(value())).toBe(true);
  expect(parseMatrixV1(value()).rows[0]?.steps).toEqual([{do:"verify",id:"painted-preview"}]);
  const inline=value();
  Object.assign(inline.rows[0]!.steps[0]!,{script:"return true"});
  expect(ajv(inline)).toBe(false);
  expect(()=>parseMatrixV1(inline)).toThrow("Invalid interaction matrix");
 });
 test("polls a named verifier while the same step remains active",async()=>{
  const page=fakePage([]);
  let attempts=0;
  const receipt=await runMatrixRowV1(parseMatrixV1(value()),"paint",{...run("de"),verify:{"painted-preview":async(port,signal)=>{
   expect(port).toBe(page);
   expect(signal.aborted).toBe(false);
   if(++attempts===1)throw Error("no painted rectangle");
  }}},page);
  expect(receipt.passed).toBe(true);
  expect(attempts).toBe(2);
 });
 test("reports an absent verifier and the last failed observation",async()=>{
  const matrix=parseMatrixV1(value()),page=fakePage([]);
  const missing=await runMatrixRowV1(matrix,"paint",run("de"),page);
  expect(missing.failure?.phase).toBe("step-1-verify");
  expect(missing.failure?.de).toContain("fehlt");
  const failed=await runMatrixRowV1(matrix,"paint",{...run("de"),verify:{"painted-preview":async()=>{throw Error("no painted rectangle");}}},page);
  expect(failed.failure?.phase).toBe("step-1-verify");
  expect(failed.failure?.de).toContain("no painted rectangle");
 });
});

describe("matrix download steps",()=>{
 const download=(extra:object={})=>matrix({rows:[{id:"export",description:name("Export","Export"),budgetMs:400,steps:[{do:"download",target:{role:"application",name:"forms:design"},key:"ControlOrMeta+Shift+E",extension:".stl",minBytes:1000,...extra}]}]});
 const ajv=new Ajv2020({strict:false}).compile({...schema,$ref:"#/definitions/Matrix"});
 const canvas=(language:LabelLanguageV1)=>[{role:"application",name:texts.design[language]}];
 test("a download step is admitted by both validators",()=>{expect(ajv(download())).toBe(true);});
 test("a download of the declared extension and size passes after pressing the key on the target",async()=>{
  const page=fakePage(canvas("de"));
  expect((await runMatrixRowV1(download(),"export",run("de"),page)).passed).toBe(true);
  expect(page.log).toEqual(['download ControlOrMeta+Shift+E application "Entwurf"']);
 });
 test("a download verifier receives the captured bytes and refuses invalid content",async()=>{
  const content=new Uint8Array(2048),page=fakePage(canvas("de")),requests:(boolean|undefined)[]=[];
  page.download=async(_target,_key,_signal,capture)=>{
   requests.push(capture);
   return{filename:"export.stl",bytes:content.byteLength,...capture?{content}:{}};
  };
  const verifyDownload=({filename,content:payload}:Readonly<{filename:string;content:Uint8Array}>)=>{
   expect(filename).toBe("export.stl");
   expect(payload).toEqual(content);
   if(payload[0]!==1)throw Error("missing geometry");
  };
  const failed=await runMatrixRowV1(download(),"export",{...run("de"),verifyDownload},page);
  expect(failed.failure?.phase).toBe("step-1-download");
  expect(failed.failure?.de).toContain("missing geometry");
  content[0]=1;
  expect((await runMatrixRowV1(download(),"export",{...run("de"),verifyDownload},page)).passed).toBe(true);
  expect((await runMatrixRowV1(download(),"export",run("de"),page)).passed).toBe(true);
  expect(requests).toEqual([true,true,false]);
 });
 test("a file with the wrong extension or too few bytes ends the row naming what arrived",async()=>{
  const wrong=await runMatrixRowV1(download(),"export",run("en"),fakePage(canvas("en"),[],{filename:"export.obj",bytes:2048}));
  expect(wrong.failure?.en).toContain('has {"filename":"export.obj","bytes":2048}, expected {"extension":".stl","minBytes":1000}');
  const empty=await runMatrixRowV1(download(),"export",run("de"),fakePage(canvas("de"),[],{filename:"export.stl",bytes:0}));
  expect(empty.failure?.de).toContain('hat {"filename":"export.stl","bytes":0}, erwartet');
 });
});

describe("matrix upload steps",()=>{
 const step={do:"upload",target:{role:"application",name:"forms:design"},key:"Enter",filename:"part.svg",content:"<svg/>"};
 const upload=()=>matrix({rows:[{id:"import",description:name("Import","Import"),budgetMs:400,steps:[step]}]});
 const ajv=new Ajv2020({strict:false}).compile({...schema,$ref:"#/definitions/Matrix"});
 test("an upload step is admitted by both validators and a path in the file name by neither",()=>{
  expect(ajv(upload())).toBe(true);
  const bad={...upload(),rows:[{...upload().rows[0]!,steps:[{...step,filename:"../part.svg"}]}]};
  expect(ajv(bad)).toBe(false);
  expect(()=>parseMatrixV1(bad)).toThrow();
 });
 test("an upload answers the file chooser of the target with the authored file",async()=>{
  const page=fakePage([{role:"application",name:texts.design.de}]);
  expect((await runMatrixRowV1(upload(),"import",run("de"),page)).passed).toBe(true);
  expect(page.log).toEqual(['upload Enter application "Entwurf" part.svg 6']);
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
