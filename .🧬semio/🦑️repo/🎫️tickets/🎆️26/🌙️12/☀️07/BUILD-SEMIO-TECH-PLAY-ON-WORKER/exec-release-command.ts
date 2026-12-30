/** 🍎️ Replaces the consented macOS launcher with the native repository command in the same service process. */
import{createHash}from"node:crypto";
import{accessSync,closeSync,constants,lstatSync,openSync,readFileSync,readSync}from"node:fs";
import{homedir}from"node:os";
import{delimiter,join}from"node:path";

function fileDigestV1(path:string):string{
 const fd=openSync(path,"r"),hash=createHash("sha256"),bytes=Buffer.allocUnsafe(1024*1024);
 try{for(;;){const count=readSync(fd,bytes,0,bytes.length,null);if(count===0)break;hash.update(bytes.subarray(0,count));}return hash.digest("hex");}finally{closeSync(fd);}
}

/** 🔐️ Verifies the pinned pair again at process replacement and scopes its binary to this command. */
export function releaseFrontendV1(binary:string,environment:NodeJS.ProcessEnv,home:string):{binary:string;environment:NodeJS.ProcessEnv}{
 const names=["SEMIO_RELEASE_FRONTEND_ID","SEMIO_RELEASE_FRONTEND_SHA256","SEMIO_RELEASE_SOURCE_SHA256"] as const;
 if(names.every(name=>environment[name]===undefined))return{binary,environment};
 const[id,frontend,release]=names.map(name=>environment[name]);
 if(!id||!frontend||!release||![id,frontend,release].every(value=>/^[0-9a-f]{64}$/u.test(value))||binary!==join(home,".local/bin/repo"))throw Error("A complete authorized native frontend pin is required");
 const directory=join(home,".local/share/semio/repo/g",id);
 if(!lstatSync(directory).isDirectory())throw Error("Native frontend generation directory required");
 const regular=(name:string)=>{const path=join(directory,name);if(!lstatSync(path).isFile())throw Error("Native frontend regular file required");return path;};
 const pair=JSON.parse(readFileSync(regular("pair.json"),"utf8")),actual=regular("repo"),source=regular("release-source.json");
 if(Object.keys(pair).sort().join(",")!=="frontend,platform,release,version"||pair.version!==1||pair.platform!=="darwin"||pair.frontend!==frontend||pair.release!==release||fileDigestV1(actual)!==frontend||fileDigestV1(source)!==release)throw Error("Native frontend pair did not verify");
 accessSync(actual,constants.X_OK);
 return{binary:actual,environment:{...environment,SEMIO_REPO_BINARY:actual,PATH:directory+delimiter+(environment.PATH??"")}};
}

if(import.meta.main){
 const [binary,...arguments_]=process.argv.slice(2);
 if(!binary||!arguments_.length||typeof process.execve!=="function")throw Error("An exact native repository command and process replacement support are required");
 const selected=releaseFrontendV1(binary,process.env,homedir());
 process.execve(selected.binary,[selected.binary,...arguments_],selected.environment);
}
