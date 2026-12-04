/** 🧬️ Observes exactly the published conformance-record keys used by the retained producer. */
import {readFileSync} from "node:fs";
import {homedir} from "node:os";
import {join,relative,resolve} from "node:path";
import {pathToFileURL} from "node:url";

const [checkout,fixture]=process.argv.slice(2);
const library=resolve(checkout,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library");
const stamps=join(library,"🏗️build/🕸️graph/📥️inference/🔖️stamps");
const directory=join(stamps,"🧮️conformance");
const {CONFORMANCE_CORPUS_V1,closureFilesV1,closureKeyV1,readRecordV1,sha256V1}=await import(pathToFileURL(join(directory,"🟨️.mjs")).href);
const protocol=JSON.parse(readFileSync(join(stamps,"🧬️schema/🔣️.json"),"utf8")).definitions.Protocol.const;
const previouslyObserved=JSON.parse(readFileSync(fixture,"utf8")).actual.rows;
const records=join(homedir(),"Library/Caches/semio/inference-conformance");
const codeFiles=["🟨️.mjs","🔣️.json","🏃️runners/🟨️.mjs","🧬️schema/🔣️.json"].map(name=>relative(library,join(directory,name)));

for(let attempt=0;attempt<6;attempt++){
 const start=performance.now(), results=[];
 for(const id of protocol.derived){
  const provider=CONFORMANCE_CORPUS_V1.providers[id];
  const files=[...new Set([...closureFilesV1(provider.entries,library),...provider.schemas,...Object.values(provider.fixtures),...codeFiles])].sort();
  const key=closureKeyV1(id,files,path=>sha256V1(readFileSync(resolve(library,path))));
  const stamp=readRecordV1(records,id,key,protocol.inferrers[id].stamp)?.stamp??null;
  const previous=previouslyObserved.find(row=>row.kind==="stamp"&&row.path==="inferrer:"+id)?.fact??null;
  results.push({id,key,files:files.length,stamp,previous,same:stamp!==null&&stamp===previous});
 }
 console.log(JSON.stringify({version:1,elapsedMs:performance.now()-start,results}));
}
