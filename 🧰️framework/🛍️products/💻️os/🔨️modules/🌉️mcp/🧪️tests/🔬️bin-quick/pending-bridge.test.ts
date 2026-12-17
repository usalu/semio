import{test,expect}from"bun:test";
import{Database}from"bun:sqlite";
import rows from"./pending-bridge.json" with{type:"json"};
test("pending listener transfer law agrees with SQLite",()=>{const db=new Database(":memory:");try{for(const row of rows){const result=db.query("select 1-?1 as cancels").get(Number(row.transfer)) as {cancels:number};expect(result.cancels,row.id).toBe(row.cancels);}}finally{db.close();}});
