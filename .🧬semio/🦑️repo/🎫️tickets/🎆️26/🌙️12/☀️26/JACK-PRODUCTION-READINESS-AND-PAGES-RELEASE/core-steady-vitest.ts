import {join} from "node:path";
const root=join(import.meta.dirname,"🗑️generated","core-steady");
export default {
 root,
 resolve:{alias:[
  {find:"../🟦️.ts",replacement:join(root,"cache.ts")},
  {find:"./🧫️fixtures/abort.json",replacement:join(root,"fixture.json")},
 ]},
 test:{include:["test.ts"]},
};
