import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import rows from"./wide-copy.json"with{type:"json"};

test("wide copy quotes preserve the bounded source-turn currencies",()=>{
 const db=new Database(":memory:"),query=db.query("SELECT CASE WHEN ?1 THEN max(?2,?3) ELSE ?2 END AS copied, ?4 AS capacity, ?5 AS released, ?6 AS depth");
 try{for(const row of rows){const result=query.get(+row.chaining,row.copy,row.window,7,11,3);expect(result).toEqual({copied:row.expected,capacity:7,released:11,depth:3});}}finally{db.close();}
});
