import {test,expect} from 'bun:test';
import {Database} from 'bun:sqlite';
import vectors from './bim-window-retirement-roster.vectors.json';

test('current roster membership cannot decide whether a retirement belongs to a prior mount',()=>{
 using db=new Database(':memory:');
 const oracle=db.query('select exists(select 1 from json_each(?1) where value=?2) as present');
 const decisions=vectors.cases.map(row=>({row,present:(oracle.get(JSON.stringify(row.roster),row.event) as {present:number}).present}));
 expect(decisions.map(x=>x.present)).toEqual([1,1]);
 expect(decisions.map(x=>x.row.expectedDeliver)).toEqual([true,false]);
});
