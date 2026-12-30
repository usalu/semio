import {expect,test} from "bun:test";
import Ajv from "ajv";
import fixture from "./raster-close-health.fixture.json" with {type:"json"};
import {assertRasterCloseHealthV1} from "./raster-close-health.ts";

test("close health accepts only a completed menu action without new faults",()=>{
  const schema={type:"object",required:["menu","stopped","log","errors"],properties:{menu:{const:"ok"},stopped:{const:false},log:{type:"array",items:{const:"uncaught ResizeObserver loop completed with undelivered notifications."}},errors:{type:"array",maxItems:0}}};
  const valid=new Ajv().compile(schema);
  for(const row of fixture.cases){const value={menu:row.menu,stopped:row.stopped,log:row.log,errors:row.errors};expect(Boolean(valid(value)),row.name).toBe(row.ok);if(row.ok)expect(()=>assertRasterCloseHealthV1(value),row.name).not.toThrow();else expect(()=>assertRasterCloseHealthV1(value),row.name).toThrow();}
});
