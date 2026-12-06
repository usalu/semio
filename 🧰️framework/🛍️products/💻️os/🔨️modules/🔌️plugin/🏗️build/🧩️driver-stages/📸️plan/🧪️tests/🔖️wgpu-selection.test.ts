import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import fixture from "./🔖️wgpu-selection.json";
import {preparedWgpuCargoSelectionV1} from "../../../../../../../🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🧊️wgpu/📋️selection/🟦️.ts";

test("prepared renderer selection is exact and does not import the playground command",()=>{
 const selection=preparedWgpuCargoSelectionV1(),db=new Database(":memory:");try{const oracle=db.query("select json_extract(?1,'$.manifest') manifest, json_extract(?1,'$.packages[0]') package").get(JSON.stringify(fixture)) as {manifest:string;package:string};expect(selection.manifest).toBe(oracle.manifest);expect(selection.packages).toEqual([oracle.package]);expect(Object.isFrozen(selection)&&Object.isFrozen(selection.packages)).toBe(true);}finally{db.close();}
 const held=readFileSync(new URL("../✅️held/🟦️.ts",import.meta.url),"utf8");expect(held).not.toContain('playground/🟦️.ts"');expect(held).toContain("🧊️wgpu/📋️selection/🟦️.ts");
});
