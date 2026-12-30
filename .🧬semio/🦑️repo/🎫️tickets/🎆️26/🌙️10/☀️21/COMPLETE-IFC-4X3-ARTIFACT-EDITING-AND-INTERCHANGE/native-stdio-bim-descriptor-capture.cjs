const {spawn}=require("node:child_process");
const {closeSync,openSync,readFileSync}=require("node:fs");
const {join}=require("node:path");
const [directory, ...requested]=process.argv.slice(2);
if (!directory) throw new Error("Missing ticket output directory");
const log=join(directory,"stdio-bim-describe-"+Date.now()+".log");
const output=openSync(log,"wx");
const argumentsForRepo = requested.length ? requested : ["dev","browser-describe","stdio-bim"];
const child=spawn("repo",argumentsForRepo,{env:process.env,stdio:["ignore",output,output]});
closeSync(output);
console.log("Native descriptor capture "+log);
child.once("error",error=>{console.error(error);process.exitCode=1;});
child.once("close",(code,signal)=>{
 const lines=readFileSync(log,"utf8").split("\n");
 const diagnostics = lines.filter(line => /^error(?:\[[A-Z]\d+\])?:|^\s*error:|^\s*--> .*:\d+:\d+|^\s*Finished |ended with exit code/i.test(line));
 for (const line of [...new Set(diagnostics)].slice(0, 20)) console.log(line.slice(0, 800));
 console.log(JSON.stringify({code,signal,lines:lines.length,log}));
 process.exitCode=code??1;
});
