import {join,resolve} from "node:path";
import {mkdir,readFile,writeFile} from "node:fs/promises";
import {admitAcceptanceSite} from "./static-site-seal.mjs";
import {servePagesStatic} from "./serve-pages-static.ts";
import {jobEnvironment} from "./static-acceptance-plan.mjs";
import {publishNamedEditTerminal} from "./named-figure-edit-evidence.mjs";
const [siteArg,sealArg,name,...extra]=process.argv.slice(2);
if(!siteArg||!sealArg||!/^[a-z][a-z0-9-]{0,20}$/u.test(name??"")||extra.length)throw Error("Usage: named-figure-edit-sealed.ts <site> <seal> <fresh-run>");
const site=resolve(siteArg),seal=JSON.parse(await readFile(resolve(sealArg),"utf8")),proof=await admitAcceptanceSite(site,seal),output=join(import.meta.dir,"🗑️generated",name);
await mkdir(output,{recursive:false});await writeFile(join(output,"seal-before.json"),JSON.stringify(proof.identity,null,2));
const server=await servePagesStatic(site);let code=1;
try{const child=Bun.spawn(["repo","capacity","run","--memory=1400","--","repo","tools","exec","--light","bun","--",join(import.meta.dir,"named-figure-edit-journey.ts"),"en","de"],{env:jobEnvironment({script:"named-figure-edit-journey.ts",env:{}},process.env,server.url.href,name+"/browser",join(output,"fixtures")),stdout:"inherit",stderr:"inherit"});code=await child.exited}
finally{server.stop(true);const terminal=await publishNamedEditTerminal({output,site,code,expected:proof.identity,verify:async()=>{await proof.assertUnchanged();const after=await admitAcceptanceSite(site,seal);await writeFile(join(output,"seal-after.json"),JSON.stringify(after.identity,null,2),{flag:"wx"});return after.identity}});if(!terminal.pass)code=1}process.exitCode=code;
