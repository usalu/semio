import {spawn,spawnSync,execFileSync,execSync} from "node:child_process";
import {readFileSync} from "node:fs";

const [data,bin,temporary,outside]=process.argv.slice(2),fixture=JSON.parse(readFileSync(data,"utf8"));
const place=word=>word.replaceAll("$BIN",bin).replaceAll("$TMP",temporary).replaceAll("$OUT",outside);
const environment={...process.env,PATH:bin,INVENTED_OWN_IMAGE:temporary+"/"+fixture.ownImage};
const done=child=>new Promise(resolve=>child.on("close",resolve));
const ways={
 spawnSync:([program,...words])=>spawnSync(program,words,{env:environment}),
 spawn:([program,...words])=>done(spawn(program,words,{env:environment,stdio:"ignore"})),
 execFileSync:([program,...words])=>execFileSync(program,words,{env:environment,stdio:"ignore"}),
 execSync:argv=>execSync(argv.map(word=>`'${word}'`).join(" "),{env:environment,stdio:"ignore"}),
 shell:argv=>spawnSync(argv.map(word=>`'${word}'`).join(" "),{env:environment,shell:true}),
 "Bun.spawnSync":argv=>Bun.spawnSync(argv,{env:environment}),
 "Bun.spawn":argv=>Bun.spawn(argv,{env:environment,stdout:"ignore"}).exited,
};
const attempt=async work=>{try{await work();return "started";}catch(error){return error.code==="SEMIO_MACHINE_COMMAND"?error.message:"failed "+error.message;}};
const out={cases:[],ways:[]};
for(const row of fixture.cases)out.cases.push(await attempt(()=>ways.spawnSync(row.argv.map(place))));
for(const way of fixture.ways)out.ways.push(await attempt(()=>ways[way](["tmutil","thinlocalsnapshots","/way/"+way,"1","4"])));
process.stdout.write(JSON.stringify(out));
