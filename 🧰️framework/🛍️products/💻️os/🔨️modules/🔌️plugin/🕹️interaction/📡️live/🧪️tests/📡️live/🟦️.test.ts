import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import fixture from "./incarnation-fence.json";

test("identical bytes do not make a replaced document incarnation current",()=>{
 const schema={type:"object",required:["captured","cases"],additionalProperties:false,properties:{captured:{type:"integer",minimum:0},cases:{type:"array",items:{type:"object",required:["id","current","generationOffset","started","cancel"],additionalProperties:false,properties:{id:{type:"string"},current:{type:"integer",minimum:0},generationOffset:{type:"integer",minimum:0},started:{type:"boolean"},cancel:{type:"boolean"}}}}}};
 expect(new Ajv({strict:true}).validate(schema,fixture)).toBe(true);
 const db=new Database(":memory:");try{const query=db.query("SELECT ?1 <> ?2 OR ?3 <> 0 AS stale");for(const row of fixture.cases)expect(Boolean((query.get(fixture.captured,row.current,row.generationOffset) as {stale:number}).stale)).toBe(row.cancel)}finally{db.close()}
});
