import {expect,test} from 'bun:test';
import {Database} from 'bun:sqlite';
import Ajv from 'ajv';
import cases from './input-store-custody-cases.json' with {type:'json'};
import schema from './input-store-custody-cases.schema.json' with {type:'json'};

test('a live reader excludes either deletion until release',()=>{
 expect(new Ajv().validate(schema,cases)).toBe(true);
 const db=new Database(':memory:');
 try{
  db.exec('create table claims(kind text not null); create table product(key text primary key);');
  for(const row of cases.cases){
   db.exec("delete from claims; delete from product; insert into product values ('key')");
   if(row.reader)db.query('insert into claims values (?)').run('reader');
   db.query("delete from product where key='key' and not exists(select 1 from claims where kind='reader')").run();
   const state=db.query<{remaining:number},[]>('select count(*) remaining from product').get()!;
   expect(state.remaining===0,row.id+' '+row.operation).toBe(row.removes);
  }
 }finally{db.close();}
});
