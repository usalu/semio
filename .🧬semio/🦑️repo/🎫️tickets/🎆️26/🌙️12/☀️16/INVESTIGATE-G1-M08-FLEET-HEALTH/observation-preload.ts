import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {homedir} from "node:os";
import {join} from "node:path";
Bun.plugin({name:"observation-candidate-read-only",setup(builder){
 builder.onLoad({filter:/📏️decision\/👁️observation\/🟦️\.ts$/u,namespace:"file"},()=>{
  const path=join(homedir(),".l/3f08/c/1607f4ee4838/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/👁️observation/🟦️.ts"),contents=readFileSync(path,"utf8");
  if(createHash("sha256").update(contents).digest("hex")!=="6abbabc9d79cf90a39fe47113435b0a8d967d82d540e53905d6ba7f577b92a1d")throw Error("snapshot changed");
  return {contents,loader:"ts"};
 });
}});
