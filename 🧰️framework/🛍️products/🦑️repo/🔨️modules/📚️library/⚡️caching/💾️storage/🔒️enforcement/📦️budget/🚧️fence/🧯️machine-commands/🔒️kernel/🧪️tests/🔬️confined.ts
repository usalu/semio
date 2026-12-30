/** 🔬️ Confines itself against an invented service manager and tries every way to start it, script files included. Usage: bun 🔬️confined.ts <launchctl> <script> */
import {confineProcessV1} from "../🟦️.ts";
const [tool,script]=process.argv.slice(2) as [string,string],reason=await confineProcessV1([tool,"/bin/launchctl"]);
const ran=(argv:string[]):number|string=>{try{return Bun.spawnSync(argv,{stdout:"ignore",stderr:"ignore"}).exitCode;}catch(error){return (error as {code?:string}).code??"refused";}};
const rows={path:ran([tool,"bootstrap","x"]),shell:ran(["/bin/sh","-c",`${tool} load x`]),script:ran([script]),clean:ran(["env","-i","/bin/sh",script]),detached:ran(["python3","-c","import subprocess,sys;sys.exit(subprocess.Popen([sys.argv[1]],start_new_session=True).wait())",script]),grandchild:ran([process.execPath,"-e",`process.exit(Bun.spawnSync([${JSON.stringify(script)}],{stderr:"ignore"}).exitCode)`]),real:ran(["/bin/launchctl","version"])};
console.log(JSON.stringify({reason:reason??null,rows,ps:ran(["ps","-p","1"]),plain:ran(["/usr/bin/true"])}));
