import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import Ajv from "ajv";
import fixture from "./xlsx-navigation.fixture.json" with {type:"json"};
import schema from "./xlsx-navigation.schema.json" with {type:"json"};

test("XLSX navigation reference cases agree with openpyxl and SQLite",()=>{
 expect(new Ajv().validate(schema,fixture)).toBe(true);
 const python=process.env.XLSX_ORACLE_PYTHON??"python3",script=fileURLToPath(new URL("./xlsx-navigation-oracle.py",import.meta.url)),run=Bun.spawnSync([python,script]);
 expect(run.exitCode,run.stderr.toString()).toBe(0);
 const result=JSON.parse(run.stdout.toString());expect(result.coordinateCases).toBe(fixture.coordinates.length);expect(result.sparseCells).toBe(fixture.cells.length);expect(result.matches).toEqual(fixture.matches);expect(result.goTo).toBe(fixture.goTo.id);expect(result.turns.every((turn:number)=>turn<=fixture.turnLimit)).toBe(true);
});
