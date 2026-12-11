import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import fixture from "./🎯️pick.json" with {type:"json"};
import {filledInterior} from "./🎯️pick.mjs";

test("pixel neighborhood inference agrees with a spatial SQLite oracle",()=>{
 const schema={type:"object",required:["version","width","height","radius","fill","tolerance","cases"],additionalProperties:false,properties:{version:{const:1},width:{type:"integer",minimum:3},height:{type:"integer",minimum:3},radius:{const:1},fill:{type:"array",minItems:3,maxItems:3,items:{type:"integer"}},tolerance:{type:"integer",minimum:0},cases:{type:"array",items:{type:"object",required:["name","rectangle","expected"],additionalProperties:false,properties:{name:{type:"string"},rectangle:{type:"array",minItems:4,maxItems:4,items:{type:"integer"}},expected:{anyOf:[{type:"null"},{type:"array",minItems:2,maxItems:2,items:{type:"integer"}}]}}}}}};
 expect(new Ajv({strict:true}).validate(schema,fixture)).toBe(true);
 const db=new Database(":memory:");try{db.exec("create table pixel(x integer,y integer,filled integer)");for(const row of fixture.cases){db.exec("delete from pixel");const pixels=new Uint8Array(fixture.width*fixture.height*4),[left,top,w,h]=row.rectangle;for(let y=0;y<fixture.height;y++)for(let x=0;x<fixture.width;x++){const filled=x>=left&&x<left+w&&y>=top&&y<top+h,index=(y*fixture.width+x)*4;pixels.set(filled?[...fixture.fill,255]:[255,255,255,255],index);db.query("insert into pixel values(?,?,?)").run(x,y,Number(filled));}const match=db.query("select p.x,p.y from pixel p where p.x between 1 and ?1-2 and p.y between 1 and ?2-2 and (select sum(q.filled) from pixel q where abs(q.x-p.x)<=1 and abs(q.y-p.y)<=1)=9 order by p.y,p.x limit 1").get(fixture.width,fixture.height) as {x:number;y:number}|null;const expected=match?[match.x,match.y]:null,actual=filledInterior(pixels,fixture.width,fixture.height,fixture.fill,fixture.tolerance,fixture.radius);expect(expected).toEqual(row.expected);expect(actual?[actual.x,actual.y]:null).toEqual(expected);}}finally{db.close();}
});
