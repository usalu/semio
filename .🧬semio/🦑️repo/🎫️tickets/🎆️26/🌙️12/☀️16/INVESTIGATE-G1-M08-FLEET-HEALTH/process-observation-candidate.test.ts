import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {homedir} from "node:os";
import {join} from "node:path";
let loaded=false,samplingLoaded=false;
Bun.plugin({name:"observation-candidate-in-memory",setup(builder){
 builder.onLoad({filter:/📏️decision\/👁️observation\/🟦️\.ts$/u,namespace:"file"},()=>{
  const path=join(homedir(),".l/3f08/c/1607f4ee4838/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/👁️observation/🟦️.ts"),contents=readFileSync(path,"utf8");
  if(createHash("sha256").update(contents).digest("hex")!=="6abbabc9d79cf90a39fe47113435b0a8d967d82d540e53905d6ba7f577b92a1d")throw Error("snapshot changed");
  loaded=true;
  return {contents,loader:"ts"};
 });
 builder.onLoad({filter:/📡️sampling\/🟦️\.ts$/u,namespace:"file"},()=>{
  const path=join(homedir(),".l/3f08/s/repo/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🟦️.ts"),contents=readFileSync(path,"utf8");
  if(createHash("sha256").update(contents).digest("hex")!=="dc19fa07fdbe870e041597b1a23f015c124b43dfc51bcc92c4badec39304b4a2")throw Error("sampling snapshot changed");
  samplingLoaded=true;
  return {contents,loader:"ts"};
 });

}});
await import("../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/💳️process-credit/🟦️.test.ts");
test("observation candidate was loaded",()=>{expect(loaded).toBe(true);expect(samplingLoaded).toBe(true);});
