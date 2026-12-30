import {expect,test} from 'bun:test';
import {Database} from 'bun:sqlite';
import Ajv from 'ajv';
import fixture from './grid2d-packed-swap-cases.json' with {type:'json'};
import schema from './grid2d-packed-swap-cases.schema.json' with {type:'json'};
import {grid2dSwapProof} from './grid2d-packed-swap-proof.ts';

test('packed rule swap requires an exact reversible and reopened document',()=>{
 expect(new Ajv().validate(schema,fixture)).toBe(true);
 const db=new Database(':memory:');
 try{
  for(const row of fixture.cases){
   const before=structuredClone(fixture.before),after=structuredClone(before),id=fixture.ruleId,rule=after.rules[0]!;
   [rule.tileAId,rule.tileBId]=[rule.tileBId,rule.tileAId];
   let reopened=structuredClone(after),restored=structuredClone(before);
   if(row.change==='original')after.rules[0]=structuredClone(before.rules[0]!);
   if(row.change==='direction')rule.direction='LEFT';
   if(row.change==='permission')rule.allowed=true;
   if(row.change==='other-rule')after.rules[1]!.allowed=false;
   if(row.change==='pin')after.pinned[0]!.x=9;
   if(row.change==='reopen')reopened.seed++;
   if(row.change==='restore')restored.seed++;
   if(row.change==='duplicate')before.rules.push(structuredClone(before.rules[0]!));
   if(row.change==='same')before.rules[0]!.tileBId=before.rules[0]!.tileAId;
   if(row.change==='missing-tile')before.tiles=before.tiles.filter(tile=>tile.id!=='swap-b');
   if(row.change==='conflict')before.rules.push({id:'reverse',tileAId:'swap-b',tileBId:'swap-a',direction:'TOP',allowed:false});
   if(!['reopen','restore','duplicate','same','missing-tile','conflict'].includes(row.change))reopened=structuredClone(after);
   const proof=grid2dSwapProof({before,after,reopened,restored,ruleId:id});
   expect(proof,row.id).toBe(row.accept);
   const oracle=db.query<{accepted:number},[string,string,string,string,string]>(`select
     json_extract(?1,'$.schema')='s.wfc.grid2d'
     and (select count(*) from json_each(?1,'$.rules') where json_extract(value,'$.id')=?5)=1
     and json_extract(?1,'$.rules[0].tileAId')<>json_extract(?1,'$.rules[0].tileBId')
     and (select count(*) from json_each(?1,'$.tiles') where json_extract(value,'$.id') in (json_extract(?1,'$.rules[0].tileAId'),json_extract(?1,'$.rules[0].tileBId')))=2
     and (select count(*) from json_each(?1,'$.rules') where json_extract(value,'$.id')<>?5 and json_extract(value,'$.tileAId')=json_extract(?1,'$.rules[0].tileBId') and json_extract(value,'$.tileBId')=json_extract(?1,'$.rules[0].tileAId') and json_extract(value,'$.direction')=json_extract(?1,'$.rules[0].direction'))=0
     and json_set(json(?1),'$.rules[0].tileAId',json_extract(?1,'$.rules[0].tileBId'),'$.rules[0].tileBId',json_extract(?1,'$.rules[0].tileAId'))=json(?2)
     and json(?2)=json(?3) and json(?1)=json(?4) as accepted`);
   expect(oracle.get(JSON.stringify(before),JSON.stringify(after),JSON.stringify(reopened),JSON.stringify(restored),id)?.accepted,row.id).toBe(Number(row.accept));
  }
 }finally{db.close();}
});
