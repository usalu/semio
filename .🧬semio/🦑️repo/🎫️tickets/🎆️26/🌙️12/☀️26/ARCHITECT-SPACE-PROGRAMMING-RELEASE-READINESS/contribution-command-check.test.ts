import {test, expect} from "bun:test";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
import {appContributionCommandV1,contributionCommandArgumentsV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧩️contributions/📨️command/🟦️.ts";
test("contribution command resolves declared receiver and exact argument shape",()=>{
 const rows=JSON.parse(readFileSync(new URL("./contribution-command-cases.json",import.meta.url),"utf8"));const db=new Database(":memory:");try {
 for(const row of rows){const command=appContributionCommandV1({commands:row.commands} as any);expect(command??null).toEqual(row.command);if(command){const args=contributionCommandArgumentsV1(command,row.json);expect(args).toEqual(row.arguments);if(command.id==="installWorkshopCatalog"){const oracle=db.query("SELECT json(?) AS value").get(row.json) as {value:string};expect(JSON.parse(oracle.value)).toEqual((args as any).entries);}}}
 expect(()=>contributionCommandArgumentsV1({id:"installWorkshopCatalog"},"{}")).toThrow();expect(()=>contributionCommandArgumentsV1({id:"installWorkshopCatalog"},"invalid")).toThrow();
 }finally{db.close();}
});
