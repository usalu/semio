import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {createRequire} from "node:module";
import {join} from "node:path";
import touch from "./acceptance-touch.json" with {type:"json"};
import cases from "./acceptance-touch-cases.json" with {type:"json"};
import manifest from "./acceptance-features.json" with {type:"json"};
import {assessCoverage} from "./acceptance-coverage.mjs";
import {acceptanceSuiteEnvironmentV1} from "./acceptance-suite.mjs";
import {officialReceiptsComplete} from "./acceptance-host.mjs";

test("touch suite requires all six bilingual results and isolates mobile emulation",()=>{
 const sql=new Database(":memory:");try{for(const row of cases){const actual=touch.verdicts.map((step,index)=>({suite:touch.id,step,pass:!row.failed.includes(index)})).filter((_,index)=>!row.missing.includes(index));
 const expected=Boolean((sql.query("select json_array_length(?1)=0 and json_array_length(?2)=0 ok").get(JSON.stringify(row.missing),JSON.stringify(row.failed)) as {ok:number}).ok);expect(expected,row.name).toBe(row.accepted);
 const feature=manifest.features.find(feature=>feature.id==="iphone-touch")!;expect(feature.steps).toEqual(touch.verdicts.map(step=>"^touch: "+step+"$"));expect(assessCoverage([feature],actual)[0]!.pass,row.name).toBe(expected);
 }}finally{sql.close();}
 const desktop=acceptanceSuiteEnvironmentV1({PDF_JOURNEY_DEVICE:"iPad Pro",ONLY:"det"},{PDF_PANE_URL:"http://127.0.0.1:1/"});expect(desktop.PDF_JOURNEY_DEVICE).toBeUndefined();expect(desktop.ONLY).toBeUndefined();
 const mobile=acceptanceSuiteEnvironmentV1({PDF_JOURNEY_DEVICE:"iPad Pro"},{PDF_JOURNEY_DEVICE:touch.device});expect(mobile.PDF_JOURNEY_DEVICE).toBe("iPhone 13");expect(touch.steps).toEqual(["touch-en","touch-de"]);
 const require=createRequire(join(process.cwd(),"🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/package.json"));const device=require("playwright").devices[touch.device];expect(device).toBeDefined();expect(device.hasTouch).toBe(true);expect(device.isMobile).toBe(true);
});

test("official touch browser delivery requires both locales",()=>{
 const receipt=(locale:string,pass=true)=>({suite:"touch",step:"the official browser received fresh PDF 1.7 editor WASM",pass,evidence:{locale}});
 expect(officialReceiptsComplete([receipt("en-US"),receipt("de-DE")],"touch")).toBe(true);expect(officialReceiptsComplete([receipt("en-US")],"touch")).toBe(false);expect(officialReceiptsComplete([receipt("en-US"),receipt("de-DE",false)],"touch")).toBe(false);
});
