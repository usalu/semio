import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import fixture from "./child-grant-cases.json" with {type:"json"};
import schema from "./child-grant-schema.json" with {type:"json"};

test("no child socket is issued from matching values without a live owner",()=>{expect(new Ajv({strict:true}).validate(schema,fixture)).toBe(true);const db=new Database(":memory:");try{for(const row of fixture.cases){const a=fixture.authority,r=row.request,match=(db.query("select ? = ? and ? = ? and ? = ? and ? = ? and ? = ? and ? = ? and ? = ? and ? = 1 as ok").get(a.tenant,r.tenant,a.parent,r.parent,a.owner,r.owner,a.slot,r.slot,a.child,r.child,a.artifact,r.artifact,a.generation,r.generation,row.live?1:0) as {ok:number}).ok===1;expect(match,row.name).toBe(row.eligible);expect(match&&row.issuer,row.name).toBe(row.admitted);}}finally{db.close();}});
