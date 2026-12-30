import assert from "node:assert/strict";
import { join } from "node:path";
import { entries } from "./compact-stage-vitest";

const fixture=[...entries].find(([path])=>path.endsWith("/compact-stage.json"));
assert(fixture);
const shortFixture=join(import.meta.dirname,"🗑️generated","pv","mounted-cases.json");
await Bun.write(shortFixture,fixture[1]);
const suite=[...entries].find(([path])=>path.endsWith("/🧪️tests/🟦️.ts"));
assert(suite);
const lookup='join(import.meta.dir,"compact-stage.json")';
assert.equal(suite[1].split(lookup).length,2);
entries.set(suite[0],suite[1].replace(lookup,JSON.stringify(shortFixture)));

Bun.plugin({
  name:"exact-compact-stage-postimages",
  setup(builder) {
    const filter=new RegExp("^("+[...entries.keys()].map(path=>path.replace(/[.*+?^${}()|[\]\\]/g,"\\$&")).join("|")+")$","u");
    builder.onLoad({filter},({path})=>{
      const contents=entries.get(path);
      assert(contents!==undefined,path);
      if(path.endsWith(".json"))return {loader:"object",exports:{default:JSON.parse(contents)}};
      return {contents,loader:"ts"};
    });
  },
});
