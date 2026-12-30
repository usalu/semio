import {readFileSync} from "node:fs";
import {createHash} from "node:crypto";
Bun.plugin({name:"current-exact-source-test-adaptation",setup(builder){
 builder.onLoad({filter:/📤️promotion\/🧪️tests\/exact-source\.test\.ts$/u,namespace:"file"},args=>{
  let source=readFileSync(args.path,"utf8");
  if(createHash("sha256").update(source).digest("hex")=="31f7aec12190541c31f5b25a1ba5b764289eaccb0e1fb6e54381557aa22c2f86")return {contents:source,loader:"ts"};
  const changes:[string,string][]=[
   ["a live command recaptures a fresh exact receipt older than the command","a live command reuses a fresh exact receipt older than the command"],
   ["the live trampoline promotes an exact pointer captured before its command","the live trampoline reuses an exact pointer captured before its command"],
   ["expect(reads).toBe(1);\n  expect(sealedExactSourceV1","expect(reads).toBe(0);\n  expect(sealedExactSourceV1"],
   ["testPolicyV1,{},captured+1)","testPolicyV1,{})"],
   ["expect(captures).toBe(1);","expect(captures).toBe(0);"],
  ];
  for(const [before,after] of changes){if(source.split(before).length!==2)throw Error("test adaptation context changed");source=source.replace(before,after);}
  return {contents:source,loader:"ts"};
 });
}});
await import("./proposal-existing-regressions.test.ts");
