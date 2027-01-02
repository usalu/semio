/** 🚪️ Contract: `repo fleet run` takes a tool for a carried build of one or several components by its id, and the operation passes it on as a declared flag. */
import{expect,test}from"bun:test";
import{remoteRunArgumentsV1}from"../../../../⌨️command/🟦️.ts";
import{remoteOperationTableV1,resolveRemoteOperationV1}from"../../../../📐️policy/🟦️.ts";

for(const tool of["plugin-describe","component-pack","engine-bind"])test(`a carried component build takes the tool ${tool}`,()=>{
 const parsed=remoteRunArgumentsV1(["run","--on=any","cargo","carried","--source=/copy","--action=build","--configuration=prototype",`--target=${tool==="engine-bind"?"wasm32-unknown-unknown":"wasm32-wasip2"}`,"--packages=semio-a,semio-b","--lib",`--artifact-tool=${tool}`,"--output=/out","🌎️hub"]);
 expect(parsed.arguments).toMatchObject({artifactTool:tool});
 const resolved=resolveRemoteOperationV1(remoteOperationTableV1(),parsed.id,parsed.arguments);
 expect(resolved.ok&&resolved.argv).toContain(`--artifact-tool=${tool}`);
});
