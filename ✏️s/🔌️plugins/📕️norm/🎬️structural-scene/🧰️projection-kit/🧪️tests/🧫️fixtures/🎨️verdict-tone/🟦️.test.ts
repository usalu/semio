import{test,expect}from"bun:test";
import{Database}from"bun:sqlite";
import{semioSchemaAjvV1}from"@semio-tech/framework/schema/oracles/validator";
import vectors from"./🔣️.json";
import schema from"./🧬️.schema.json";
import order from"../../../../../⚖️compliance/🚦️verdict-order/🧬️schema/🔣️.json";
test("the tone of a check follows its rank in the verdict order, never its ratio",()=>{expect(semioSchemaAjvV1({strict:true}).validate(schema,vectors)).toBe(true);const db=new Database(":memory:");try{db.run("create table ranks(status text primary key, rank integer)");const names=order.enum.map((name)=>name[0]!.toUpperCase()+name.slice(1));names.forEach((name,rank)=>db.query("insert into ranks values(?,?)").run(name,rank));const tone=db.query("select case when status='Fail' then 'error' when rank<(select rank from ranks where status='Pass') then 'warning' else 'info' end tone from ranks where status=?");for(const row of vectors)expect((tone.get(row.status) as{tone:string}).tone).toBe(row.tone);}finally{db.close();}});
