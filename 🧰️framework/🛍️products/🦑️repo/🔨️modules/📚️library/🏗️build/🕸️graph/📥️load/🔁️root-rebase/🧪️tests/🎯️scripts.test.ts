import Ajv from "ajv";
import fixture from "./🔣️.json" with {type:"json"};
import {literalCommandTokensV1} from "../../../../📤️arguments/🟨️.mjs";
import {expect,test} from "bun:test";
import {rebaseGraphScriptsV1,rebaseOwnerScriptsV1} from "../🟦️.ts";

test("rebases only the declared owner script between issued lanes",()=>{
 const old="/tmp/repo",now="/tmp/repo-2",script=old+"/module/📜️script.ts";
 const command='repo "🏃️process/🧭️routing/📥️owner-command/📜️script.ts" owner-command --cwd "module" -- repo "'+script+'" support "'+old+'/argument"';
 const native='repo "⚡️caching/🦀️cargo/📜️script.ts" native owner-command --manifest "module/Cargo.toml" --cwd "module" -- repo "'+script+'" build';
 const facts={project:{name:"owner",targets:{support:{options:{command}},build:{options:{command:native,nativeOwnerCommand:{kind:"native-owner-command",program:"repo",arguments:[script,"build",old+"/argument"]}}},unrelated:{options:{command:'echo "'+script+'"'}}}},files:[],dependencies:[]};
 const moved=rebaseOwnerScriptsV1(facts,now,[old]) as typeof facts;
 expect(moved.project.targets.support.options.command).toContain(now+"/module/📜️script.ts");
 expect(moved.project.targets.support.options.command).toBe(command.replace(script,now+"/module/📜️script.ts"));
 expect(moved.project.targets.support.options.command).toContain(old+"/argument");
 expect(moved.project.targets.build.options.command).toContain(now+"/module/📜️script.ts");
 expect(moved.project.targets.build.options.nativeOwnerCommand.arguments).toEqual([now+"/module/📜️script.ts","build",old+"/argument"]);
 expect(moved.project.targets.unrelated.options.command).toBe(facts.project.targets.unrelated.options.command);
 expect(rebaseOwnerScriptsV1(facts,now,[])).toBe(facts);
 const unknown={project:{targets:{run:{options:{command:command.replace("🏃️process/🧭️routing/📥️owner-command/📜️script.ts","other/📜️script.ts")}}}}};
 expect(rebaseOwnerScriptsV1(unknown,now,[old])).toBe(unknown);
});

test("validated graph replay restores only its owner command",()=>{
 const old="/tmp/repo",now="/tmp/repo-2",script=old+"/x/📜️script.ts",command='repo "🏃️process/🧭️routing/📥️owner-command/📜️script.ts" owner-command --cwd "x" -- repo "'+script+'" run';
 const graph={projects:{owner:{name:"owner",targets:{support:{execution:{kind:"command",command}}}}}};
 const moved=rebaseGraphScriptsV1(graph,now,[old]);
 expect(moved.projects.owner.targets.support.execution.command).toContain(now+"/x/📜️script.ts");
 expect(rebaseGraphScriptsV1(graph,now,[])).toBe(graph);
});

test("portable lane fixtures restore the declared script on POSIX and Windows",()=>{
 const oracle=new Ajv({strict:true}).compile(fixture.schema);
 for(const row of fixture.cases){
  expect(oracle(row)).toBe(true);
  const command=["repo","🏃️process/🧭️routing/📥️owner-command/📜️script.ts","owner-command","--cwd","x","--","repo",row.script,"run",row.argument].map(x=>JSON.stringify(x)).join(" ");
  const facts={project:{targets:{run:{options:{command}}}}};
  const result=rebaseOwnerScriptsV1(facts,row.current,[row.former]) as typeof facts;
  const tokens=literalCommandTokensV1(result.project.targets.run.options.command);
  expect(tokens[7]).toBe(row.expected);expect(new Ajv({strict:true}).compile({const:row.expected})(tokens[7])).toBe(true);expect(tokens[9]).toBe(row.argument);
 }
});
