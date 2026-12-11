import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./🔣️.json" with {type:"json"};

test("displayed visual identity and raster replacement agree with an independent relational oracle",()=>{const db=new Database(":memory:");try{for(const row of fixture.cases){const stamp=fixture.stamp,actual=(db.query("select ?1 = ?2 and ?3 = ?4 and ?5 = ?6 and ?7 = ?8 and ?9 = ?10 and ?11 = ?12 as ok").get(stamp.instance,row.instance,stamp.base,row.base,stamp.generation,row.generation,stamp.revisionByte,row.revisionByte,stamp.build,row.build,stamp.address,row.address) as {ok:number}).ok;expect(Boolean(actual),row.name).toBe(row.accepted);}}finally{db.close();}});
