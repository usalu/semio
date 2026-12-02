import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import taxonomy from "../../../../🔣️taxonomy.json" with {type:"json"};
import {validateTaxonomy} from "../../🟦️.ts";

test("the framework manifest inputs have unique lexical order",()=>{
 const inputs=taxonomy.generatorContracts["framework-manifest"].inputPatterns,db=new Database(":memory:");
 try{
  const rows=db.query("select distinct value from json_each(?1) order by value collate binary").all(JSON.stringify(inputs)) as {value:string}[];
  expect(inputs).toEqual(rows.map(row=>row.value));
  expect(validateTaxonomy(taxonomy as never)).not.toContain('generatorContracts["framework-manifest"].inputPatterns must be unique and lexically ordered.');
 }finally{db.close();}
});
