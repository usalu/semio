import {join,resolve} from "node:path";
import {mkdir,readFile,writeFile} from "node:fs/promises";
import {admitAcceptanceSite} from "./static-site-seal.mjs";
import {servePagesStatic} from "./serve-pages-static.ts";
import {jobEnvironment} from "./static-acceptance-plan.mjs";
import {publishJpegPng} from "./jpeg-png-evidence.mjs";
const [siteArg,sealArg,name,gate,...extra]=process.argv.slice(2);
if(!siteArg||!sealArg||!/^[a-z][a-z0-9-]{0,20}$/u.test(name??"")||gate!=="--jpeg-decoder-mounted"&&gate!=="--offpage"||extra.length)throw Error("Usage after JPEG decoder is mounted: jpeg-png-sealed.ts <site> <seal> <fresh-run> (--offpage | --jpeg-decoder-mounted)");
const kind=gate==="--offpage"?"offpage":"visible",site=resolve(siteArg),seal=JSON.parse(await readFile(resolve(sealArg),"utf8")),proof=await admitAcceptanceSite(site,seal),output=join(import.meta.dir,"🗑️generated",name);
await mkdir(output,{recursive:false});await writeFile(join(output,"seal-before.json"),JSON.stringify(proof.identity,null,2),{flag:"wx"});
const server=await servePagesStatic(site);let code=1;
try{const child=Bun.spawn(["repo","capacity","run","--memory=1400","--","repo","tools","exec","--light","bun","--",join(import.meta.dir,"jpeg-png-journey.ts"),...(kind==="offpage"?["en-offpage","de-offpage"]:["en","de"])],{env:jobEnvironment({script:"jpeg-png-journey.ts",env:{}},process.env,server.url.href,name+"/browser",join(output,"fixtures")),stdout:"inherit",stderr:"inherit"});code=await child.exited}
finally{server.stop(true);const terminal=await publishJpegPng({output,site,code,kind,expected:proof.identity,verify:async()=>{await proof.assertUnchanged();const after=await admitAcceptanceSite(site,seal);await writeFile(join(output,"seal-after.json"),JSON.stringify(after.identity,null,2),{flag:"wx"});return after.identity}});if(!terminal.pass)code=1}process.exitCode=code;
