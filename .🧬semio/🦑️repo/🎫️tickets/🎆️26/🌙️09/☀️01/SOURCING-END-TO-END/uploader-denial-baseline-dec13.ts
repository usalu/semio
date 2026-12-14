import {readFileSync} from "node:fs";
import {plugin} from "bun";
plugin({name:"pre-denial-fix uploader witness",setup(build){
 build.onLoad({filter:/\/📤️uploader\/🟦️\.ts$/u},({path})=>{
  let contents=readFileSync(path,"utf8");
  const inverse=[
   ["const refill=(paused=false):number=>{","const refill=(down=false):number=>{"],
   ["||(!paused&&at<=now)","||(!down&&at<=now)"],
   ['job.claimed&&(options.signal?.aborted||client.usable())','job.claimed&&(options.signal?.aborted||client.state()!=="down")'],
   ['   if(!client.usable()){\n    queue.length=0;queued.clear();\n    if(running.size>0){await Promise.race([...running,pause(policy.pollMilliseconds)]);continue;}\n    const files=refill(true);','   if(running.size===0&&client.state()==="down"){\n    queue.length=0;queued.clear();const files=refill(true);'],
  ];
  for(const [a,b] of inverse){if(!contents.includes(a))throw Error("uploader file changed");contents=contents.replace(a,b);}
  console.error("Loaded the uploader before the denial repair");
  return {contents,loader:"ts"};
 });
}});