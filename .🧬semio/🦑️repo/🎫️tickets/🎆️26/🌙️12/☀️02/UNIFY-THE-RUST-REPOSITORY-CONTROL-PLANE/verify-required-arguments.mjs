import assert from "node:assert/strict";
import {spawnSync} from "node:child_process";
import {mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync} from "node:fs";
import {dirname, join, resolve} from "node:path";
import {fileURLToPath,pathToFileURL} from "node:url";

const [binary,root]=process.argv.slice(2);
const ticket=dirname(fileURLToPath(import.meta.url));
const modules=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules");
const read=path=>JSON.parse(readFileSync(path,"utf8"));
const cases=read(join(modules,"⌨️cli/🧫️fixtures/🚪️entrypoint/required-arguments.json"));
const rules=read(join(modules,"📚️library/🏗️build/🚪️door/🔣️.json"));
for(const operation of rules.closedSubcommands){
  for(const language of ["en","de"]) cases.push({operation,language,args:[operation,"unknown-{known}"]});
}
const door=await import(pathToFileURL(join(modules,"📚️library/🏗️build/🚪️door/🟦️.ts")).href);
const repo=mkdtempSync(join(ticket,"🗑️generated","syntax-"));
try {
  symlinkSync(join(root,"🧰️framework"),join(repo,"🧰️framework"),"dir");
  writeFileSync(join(repo,"package.json"),'{"workspaces":[]}');
  writeFileSync(join(repo,"📋️project.json"),"{}");
  for(const row of cases){
    const env={...process.env,SEMIO_WORKSPACE_ROOT:repo,REPO_ROOT:repo,SEMIO_LANGUAGE:row.language,
      SEMIO_RUNTIME_CACHE:join(repo,"empty"),SEMIO_FLEET_FETCH:"off",CARGO_NET_OFFLINE:"true"};
    const {route,language}=door.planBuildDoorV1(row.args,env);
    assert.equal(route.values.command,row.operation);
    const expected=door.renderBuildDoorRefusalV1(route,language);
    const actual=spawnSync(resolve(binary),row.args,{cwd:repo,env,encoding:"utf8",timeout:5000});
    assert.equal(actual.status,2,JSON.stringify(actual.stderr));
    assert.equal(actual.stderr.trim(),expected);
    assert.equal(actual.stdout,"");
  }
  console.log(cases.length,"public build refusals matched TypeScript before runtime provisioning");
} finally {rmSync(repo,{recursive:true,force:true});}
