import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import fixture from "./🔣️.json" with {type:"json"};
import Ajv from "ajv";
import rows from "./🔣️history-archive.json" with {type:"json"};
import schema from "./🔣️history-archive.schema.json" with {type:"json"};
import {cadSceneRowsV1,cadHistoryArchiveAcceptedV1} from "./📜️history-archive.ts";

test("managed CAD history and archive require exact restored scene",()=>{
 expect(new Ajv({strict:true}).validate(schema,rows)).toBe(true);
 using db=new Database(":memory:");const query=db.query(`with b as (select value from json_each(?1)),e as (select value from json_each(?2)),o as (select value from json_each(?3)),target as (select value from b where ?4=char(117,110,100,111) union all select value from e where ?4<>char(117,110,100,111)) select ((select count(*) from b)>0 and (select count(*)=count(distinct value) from b) and (select count(*)=count(distinct value) from e) and (select count(*)=count(distinct value) from o) and (select count(*) from e)=(select count(*)+1 from b) and not exists(select value from b except select value from e) and (select count(*) from o)=(select count(*) from target) and not exists(select value from target except select value from o)) as accepted`);
 for(const row of rows){const oracle=query.get(JSON.stringify(row.before),JSON.stringify(row.edited),JSON.stringify(row.observed),row.stage) as {accepted:number};expect(!!oracle.accepted,row.id).toBe(row.accepted);expect(cadHistoryArchiveAcceptedV1(row.before,row.edited,row.observed,row.stage),row.id).toBe(row.accepted);}
 const instance={id:"x",position:[1,2,3],rotation:[0,0,0,1],scale:[1,1,1]};expect(cadSceneRowsV1(1,[instance])).toEqual([JSON.stringify([1,"x",[1,2,3],[0,0,0,1],[1,1,1]])]);expect(()=>cadSceneRowsV1(1,[instance,instance])).toThrow();expect(()=>cadSceneRowsV1(1,[{...instance,position:[1,2,null]}])).toThrow();
});

/** 🧷️ The registered owned-browser test awaits every named stage before its custody close. */
test("managed CAD suite wires the history and public archive steps",()=>{
 const source=readFileSync(new URL("./🟦️.ts",import.meta.url),"utf8");
 const stages=["await palette(row.action)","await palette(row.undo)","await palette(row.redo)","await palette(row.exportDocument,\"editor.exportArtifactDocument\")","await page.reload(","await palette(row.importDocument,\"editor.importArtifactDocument\")","await opened","cadHistoryArchiveAcceptedV1(initial,edited,current,\"restored\")","await completeManagedCadPublicationV1("];
 let previous=-1;for(const stage of stages){const index=source.indexOf(stage);expect(index,stage).toBeGreaterThan(previous);previous=index;}
 expect(fixture.languages.map(row=>row.language)).toEqual(["en","de"]);for(const row of fixture.languages){expect(row.windows).toHaveLength(4);expect(row.opened).toContain("{file}");}
});
