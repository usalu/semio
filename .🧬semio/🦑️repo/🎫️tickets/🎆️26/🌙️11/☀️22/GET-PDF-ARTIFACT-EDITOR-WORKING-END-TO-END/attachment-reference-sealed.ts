import { join, resolve } from "node:path";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { verifySiteSeal } from "./static-site-seal.mjs";
import { servePagesStatic } from "./serve-pages-static.ts";
const gen=join(import.meta.dir,"🗑️generated"),site=resolve(process.env.PDF_SEALED_SITE??""),sealPath=resolve(process.env.PDF_SITE_SEAL??"");
if(!process.env.PDF_SEALED_SITE||!process.env.PDF_SITE_SEAL)throw Error("PDF_SEALED_SITE and PDF_SITE_SEAL are required");
const seal=JSON.parse(await readFile(sealPath,"utf8")),output=join(gen,"attachment-reference-sealed");await mkdir(output,{recursive:false});
const before=await verifySiteSeal(site,seal.captureSha256,seal);await writeFile(join(output,"seal-before.json"),JSON.stringify(before,null,2));
const server=await servePagesStatic(site);let code=1;try{const child=Bun.spawn(["repo","capacity","run","--memory=1400","--","repo","tools","exec","--light","bun","--",join(import.meta.dir,"attachment-reference-journey.ts")],{env:{...process.env,PDF_PANE_URL:server.url.href,PDF_JOURNEY_OUT:"attachment-reference-sealed/browser",PDF_JOURNEY_FIXTURES:join(output,"fixtures"),PDF_ACCEPTANCE_PYTHON:join(gen,"oracle-venv/bin/python")},stdout:"inherit",stderr:"inherit"});code=await child.exited}finally{server.stop(true);const after=await verifySiteSeal(site,seal.captureSha256,seal);await writeFile(join(output,"seal-after.json"),JSON.stringify(after,null,2))}process.exitCode=code;
