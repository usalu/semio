import {loadLocal,localPathsV1,tablesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🟦️.ts";
const tables=tablesV1(),local=await loadLocal(localPathsV1("C:/semio"),tables,"read");
console.log(JSON.stringify({at:new Date().toISOString(),queue:tables.queue.size,files:tables.files.size,generation:local.generation,recovered:local.recovered??null}));
