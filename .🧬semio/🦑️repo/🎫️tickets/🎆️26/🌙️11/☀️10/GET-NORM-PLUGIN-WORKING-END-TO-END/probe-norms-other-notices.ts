import {execFileSync} from "node:child_process";
import {mkdtempSync,rmSync} from "node:fs";
import {join} from "node:path";
import {prepareNormsCargoNoticeMetadataV1} from "../../../../../../../🏢️semio-tech/📕️norms/🔨️modules/⚖️licences/🦀️cargo/🟦️.ts";
import {normsCrateNotices} from "../../../../../../../🏢️semio-tech/📕️norms/🔨️modules/⚖️licences/🟦️.ts";
const [root,scratch,home]=process.argv.slice(2),temporary=mkdtempSync(join(scratch,"other-notices-"));
const env={...process.env,RUSTC:"rustc",CARGO_HOME:home,CARGO_NET_OFFLINE:"true",RUSTC_WRAPPER:"",RUSTC_WORKSPACE_WRAPPER:"",CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER:"",CARGO_BUILD_RUSTC_WRAPPER:"",CARGO_UNSTABLE_FEATURE_UNIFICATION:"true",CARGO_RESOLVER_FEATURE_UNIFICATION:"selected"};
const groups=[{workspace:"🧰️framework",packages:["semio-framework-surface-component","semio-framework-editor-component","semio-framework-canvas-font-assets"]},{workspace:"",packages:["semio-os-node-graph-component"]}];
try{for(const [i,group] of groups.entries()){try{const args=prepareNormsCargoNoticeMetadataV1(root,group.workspace,"wasm32-unknown-unknown",group.packages,env,join(temporary,String(i)),new AbortController().signal);const raw=execFileSync("cargo",args,{cwd:root,env,maxBuffer:256*1024*1024,timeout:120000});const notices=normsCrateNotices(JSON.parse(raw.toString("utf8")),group.packages);console.log(JSON.stringify({workspace:group.workspace||"root",bytes:raw.byteLength,notices:notices.length,withTexts:notices.filter(row=>row.texts.length).length}));}catch(error){console.log(JSON.stringify({workspace:group.workspace||"root",error:String(error)}));}}}finally{rmSync(temporary,{recursive:true,force:true});}
