/** 📣️ Runs only the import notice probe against a staged site. */
import {mkdirSync} from "node:fs";
import {resolve} from "node:path";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {args, chromium, siteContext} from "./site-context.ts";
import {scenario} from "./scenarios/82-notice-probe.ts";
const [folder, work] = process.argv.slice(2, 4).map(path => resolve(path));
mkdirSync(work!, {recursive:true});
const {server,url} = await serveStaticSite(folder!), browser = await chromium.launch({headless:true,args});
try {
  const page = await (await browser.newContext({viewport:{width:1600,height:1000},locale:"en-GB"})).newPage();
  const failed = {count:0}, context = siteContext(page,url+"?plugin=energy",work!,"notice-probe",failed);
  await scenario.run(context);
  console.log("ERRORS",JSON.stringify(context.errors));
  if (failed.count) process.exitCode = 1;
} finally {await browser.close(); server.close();}
