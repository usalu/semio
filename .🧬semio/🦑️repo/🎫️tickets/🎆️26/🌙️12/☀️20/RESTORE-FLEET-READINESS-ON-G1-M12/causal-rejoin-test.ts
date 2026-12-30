import {readFileSync} from "node:fs";
import {decide,type CausalRejoinCase} from "./causal-rejoin-candidate.ts";
import {admitV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/⚖️clash/🟦️.ts";
import {ringVerdictV1,staleWriterVerdictV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🎣️tiers/🟦️.ts";

const cases = (JSON.parse(readFileSync(new URL("./causal-rejoin.cases.json", import.meta.url), "utf8")) as {cases:CausalRejoinCase[]}).cases;
for (const c of cases) if (decide(c) !== c.expected) throw Error(c.name);
if (decide({...cases[0]!,scoped:undefined} as unknown as CausalRejoinCase) !== "defer") throw Error("unknown scope must not pass through");
const strict = admitV1([
  {hlc:"1",operation:"put",sha256:"A",base:null},
  {hlc:"2",operation:"put",sha256:"B",base:"A"},
  {hlc:"3",operation:"put",sha256:"C",base:"A"},
]);
if (strict.head !== "B" || strict.verdicts[2]?.verdict !== "stale-base") throw Error("strict helper did not keep peer head");
if (ringVerdictV1(["A"],"B","C","A") !== "apply") throw Error("ring positive control");
if (staleWriterVerdictV1(["A"],"B","C","A",0.001,900) !== "apply") throw Error("grace positive control");
const ingest = (events:readonly {hlc:number;sha:string;base:string;guarded:boolean}[]):string => {
  let head = "A", hlc = 1;
  for (const event of events) {
    if (event.guarded && event.base !== head) continue;
    if (event.hlc > hlc) { head = event.sha; hlc = event.hlc; }
  }
  return head;
};
const peer = {hlc:2,sha:"B",base:"A",guarded:false};
const rejoin = {hlc:3,sha:"C",base:"A",guarded:true};
if (ingest([peer,rejoin]) !== "B" || ingest([rejoin,peer]) !== "C") throw Error("arrival-order counterexample");
console.log(`${cases.length} scoped model cases passed; existing helper red/green contrast passed`);
