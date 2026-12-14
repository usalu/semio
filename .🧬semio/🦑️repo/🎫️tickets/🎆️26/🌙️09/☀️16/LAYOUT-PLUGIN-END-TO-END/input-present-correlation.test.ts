import{test,expect}from"bun:test";
import{Database}from"bun:sqlite";
import Ajv from"ajv";
import rows from"./input-present-correlation.fixture.json";
import schema from"./input-present-correlation.schema.json";

test("correlation examples require the same causal owner and observed surface pixels",()=>{expect(new Ajv({strict:true}).validate(schema,rows)).toBe(true);const db=new Database(":memory:");try{for(const r of rows){const sql="select json_extract(?1,'$.input')=json_extract(?1,'$.applied') and json_extract(?1,'$.input')=json_extract(?1,'$.sceneCause') and json_extract(?1,'$.surface')=json_extract(?1,'$.sceneSurface') and json_extract(?1,'$.operation')=json_extract(?1,'$.sceneOperation') and json_extract(?1,'$.scene')=json_extract(?1,'$.packetScene') and json_extract(?1,'$.generation')=json_extract(?1,'$.packetGeneration') and json_extract(?1,'$.frame')=json_extract(?1,'$.presentFrame') and json_extract(?1,'$.present')='surface' and json_extract(?1,'$.pixel')='changed' and json_extract(?1,'$.clock')='same' and json_extract(?1,'$.ordered')=1 as accepted";const value=db.query(sql).get(JSON.stringify(r))as{accepted:number};expect(Boolean(value.accepted),r.name).toBe(r.accepted);}}finally{db.close();}});
