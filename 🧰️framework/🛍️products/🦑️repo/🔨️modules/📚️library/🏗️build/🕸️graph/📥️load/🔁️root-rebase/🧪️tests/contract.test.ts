import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {rebaseGraphScriptsV1,rebaseOwnerScriptsV1} from "../🟦️.ts";

test("only declared script references move between distinct lanes",()=>{
 const old="/u/s/repo",live="/u/s/repo-2",script=old+"/x/📜️script.ts",command='repo "'+script+'" build',facts={project:{targets:{build:{options:{command}}}},label:old+"/plain",unrelated:'repo "'+old+'-other/x/📜️script.ts"'};
 using db=new Database(":memory:");const oracle=db.query("select replace(?1,?2,?3) value").get(command,old,live) as {value:string};const moved=rebaseOwnerScriptsV1(facts,live,[old]) as typeof facts;
 expect(moved.project.targets.build.options.command).toBe(oracle.value);expect(moved.label).toBe(facts.label);expect(moved.unrelated).toBe(facts.unrelated);expect(rebaseOwnerScriptsV1(facts,live,[])).toBe(facts);
 const graph={version:1,projects:{owner:{name:"owner",root:"x",targets:{build:{execution:{kind:"command",command}}}}},dependencies:[]} as const;
 const result=rebaseGraphScriptsV1(graph,live,[old]);expect(result.projects.owner.targets.build.execution.command).toBe(oracle.value);expect(graph.projects.owner.targets.build.execution.command).toBe(command);
});
