import {readFileSync,writeFileSync} from "node:fs";
import {join} from "node:path";
const args=process.argv.slice(2),lock=join(process.cwd(),"Cargo.lock"),manifest=join(process.cwd(),"Cargo.toml");
if(args[0]==="locate-project")console.log(manifest);
else if(args[0]==="update") { if(!readFileSync(lock,"utf8").includes('name = "b"')) {console.error("lock file needs to be updated");process.exitCode=101;} }
else if(args[0]==="metadata" && args.includes("--no-deps")) console.log(JSON.stringify({packages:[{manifest_path:manifest}]}));
else if(args[0]==="metadata") {writeFileSync(lock,readFileSync(lock,"utf8")+'\n[[package]]\nname = "b"\nversion = "0.1.0"\n');process.stdout.write("x".repeat(16800000));}
else process.exitCode=3;
