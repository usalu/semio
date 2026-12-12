import {test, expect} from "bun:test";
import {Database} from "bun:sqlite";
import {join, resolve} from "node:path";
import {toolchainRootsV1} from "../🟦️.ts";
import policy from "../🔣️.json" with {type:"json"};

test("toolchain roots follow the declared machine state", () => {
 const previous=process.env.SEMIO_MACHINE_STATE_DIRECTORY, state=resolve("machine-state-fixture"), workspace=resolve("workspace-fixture"), db=new Database(":memory:");
 try {
  process.env.SEMIO_MACHINE_STATE_DIRECTORY=state;
  for(const [name,path] of Object.entries(policy.roots)){
   const suffix=db.query("select substr(?1,8) as path").get(path) as {path:string};
   expect(toolchainRootsV1(workspace)[name as "dependencies"|"tools"]).toBe(join(state,...suffix.path.split("/")));
  }
 } finally {db.close();if(previous===undefined)delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;else process.env.SEMIO_MACHINE_STATE_DIRECTORY=previous;}
});
