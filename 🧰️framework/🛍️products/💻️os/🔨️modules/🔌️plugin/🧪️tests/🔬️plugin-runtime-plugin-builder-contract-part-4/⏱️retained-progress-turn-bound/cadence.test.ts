import{test,expect}from"bun:test";
import{Database}from"bun:sqlite";
import{semioSchemaAjvV1}from"@semio-tech/framework/schema/oracles/validator";
import law from"./cadence.json";
import schema from"./cadence.schema.json";
test("intervals count every callback before the last one",()=>{expect(semioSchemaAjvV1({strict:true}).validate(schema,law)).toBe(true);const db=new Database(":memory:");try{const due=db.query("with recursive calls(i) as (select 1 union all select i+1 from calls where i<?1) select count(*) filter (where i<?1 and i%?2=0) due from calls");const count=(every:number)=>(due.get(law.workCallbacks,every) as{due:number}).due;expect(count(law.checkpointEvery)).toBe(law.checkpointsBeforeLastCallback);expect(count(law.progressEvery)).toBe(law.previewsBeforeLastCallback);expect(count(law.alternateProgressEvery)).toBe(law.alternatePreviewsBeforeLastCallback);}finally{db.close();}});
