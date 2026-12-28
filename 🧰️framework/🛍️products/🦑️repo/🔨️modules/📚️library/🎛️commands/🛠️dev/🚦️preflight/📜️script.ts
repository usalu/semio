import {resolveLanguageV1} from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";
import {preflightLinesV1,preflightPortsV1,preflightV1} from "./🟦️.ts";
import {preflightTextV1} from "./📖️texts/🟦️.ts";

const root=process.cwd(),args=process.argv.slice(2),language=resolveLanguageV1(["en","de"] as const,args,process.env).language as "en"|"de";
const words=args.filter((one,at)=>!one.startsWith("--")&&args[at-1]!=="--language"),cut=args.find(one=>one.startsWith("--cut="))?.slice(6),json=args.includes("--json");
const [variant,renderer,profile]=words;
if(variant===undefined||renderer===undefined||profile!=="prototype"&&profile!=="release"){console.log(preflightTextV1(language,"usage"));process.exit(2);}
const report=await preflightV1(root,{variant,renderer,profile,...cut===undefined?{}:{cut}},preflightPortsV1,line=>{if(!json)console.log(preflightTextV1(language,"running",{check:line}));});
if(json)console.log(JSON.stringify(report));else for(const line of preflightLinesV1(report,language))console.log(line);
process.exit(report.findings.some(row=>row.severity==="refuse")?1:0);
