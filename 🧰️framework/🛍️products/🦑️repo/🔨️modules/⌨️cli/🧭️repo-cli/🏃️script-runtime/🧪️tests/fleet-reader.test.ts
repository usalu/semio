import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import corpus from "./🔣️.json" with {type:"json"};
import schema from "./fleet-reader.schema.json" with {type:"json"};

test("fleet handoff vectors match a closed schema and independent route oracle",()=>{
 const db=new Database(":memory:"),query=db.query("select ?1 = 'build' and ?2 = 1 and ?3 = 'fleet' as bound"),validate=db.query("select json_type(?1,'$.name')='text' and json_type(?1,'$.args')='array' and json_type(?1,'$.supported') in ('true','false') and json_type(?1,'$.provider') in ('true','false') and json_type(?1,'$.kind') in ('text','null') and not exists(select 1 from json_each(?1) where key not in ('name','kind','args','supported','provider','fleetReader')) as valid");
 expect(schema.additionalProperties).toBe(false);
 try{for(const row of corpus.registryHandoff){expect(Boolean((validate.get(JSON.stringify(row)) as {valid:number}).valid),row.name).toBe(true);const args:readonly string[]=row.args,separator=args.indexOf("--"),before=args.slice(0,separator<0?undefined:separator).filter(word=>!word.startsWith("--")),owner=before[0]==="build"?before[1]:before[0];expect(Boolean((query.get(row.kind,Number(row.supported),owner??null) as {bound:number}).bound),row.name).toBe("fleetReader" in row&&row.fleetReader===true);}}finally{db.close();}
});
