import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import cases from "./distribution-ingress.json" with {type:"json"};
import {distributionSelectionV1,BuildScript,LocalSiteBuildScript} from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/📜️script.ts";
import {nativeBrowserSiteSelectionV1} from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️browser-site/🧭️selection/🟦️.ts";
test("distribution imports and selects the exact native site route",()=>{
 expect(new Ajv().validate({type:"array",items:{type:"object",required:["argv","native"],properties:{argv:{type:"array",items:{type:"string"}},native:{type:"boolean"}},additionalProperties:false}},cases)).toBe(true);
 using db=new Database(":memory:");
 for(const row of cases){const expected=db.query("select ?1 = 5 and ?2 = 'repo' and ?3 = 'dev' and ?4 = 'browser-site' and ?5 = 'release'").values(row.argv.length,row.argv[0],row.argv[1],row.argv[2],row.argv[4])[0]![0];expect(Boolean(expected)).toBe(row.native);expect(Boolean(nativeBrowserSiteSelectionV1(row.argv))).toBe(row.native)}
 expect(distributionSelectionV1(["flow","react","release"],"release",true).variant).toBe("flow");
 expect(()=>distributionSelectionV1(["flow","react","release"],"prototype",true)).toThrow();
 expect(typeof BuildScript).toBe("function");expect(typeof LocalSiteBuildScript).toBe("function");
});
