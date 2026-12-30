import {execFileSync} from "node:child_process";
import {mkdtempSync,rmSync} from "node:fs";
import {join} from "node:path";
import {prepareNormsHubNoticeMetadataV1} from "../../../../../../../🏢️semio-tech/📕️norms/🔨️modules/⚖️licences/🦀️cargo/🟦️.ts";
import {normsCrateNotices} from "../../../../../../../🏢️semio-tech/📕️norms/🔨️modules/⚖️licences/🟦️.ts";

const [root,scratch,cargoHome]=process.argv.slice(2);
const directory=mkdtempSync(join(scratch,"notices-"));
const packages=["norm","norm-energy","norm-eurocode","norm-eurocode-materials","norm-eurocode-structural"].map(name=>"semio-hub-"+name+"-component");
const environment={...process.env,CARGO_HOME:cargoHome,RUSTC:"rustc",RUSTC_WRAPPER:"",RUSTC_WORKSPACE_WRAPPER:"",CARGO_BUILD_RUSTC_WRAPPER:"",CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER:"",CARGO_NET_OFFLINE:"true",CARGO_UNSTABLE_FEATURE_UNIFICATION:"true",CARGO_RESOLVER_FEATURE_UNIFICATION:"selected"};
try{
  const args=prepareNormsHubNoticeMetadataV1(root,packages,environment,directory,new AbortController().signal);
  const raw=execFileSync("cargo",args,{cwd:root,env:environment,maxBuffer:64*1024*1024,timeout:120_000});
  const notices=normsCrateNotices(JSON.parse(raw.toString("utf8")),packages);
  console.log(JSON.stringify({roots:packages.length,metadataBytes:raw.byteLength,notices:notices.length,withTexts:notices.filter(notice=>notice.texts.length).length}));
}finally{rmSync(directory,{recursive:true,force:true});}
