import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import schema from "../../🧬️schema/🔣️.json";
import rows from "./🧫️fixtures/anchored.json";
import {selectAnchoredNativeStorageBackendV1} from "../../🧭️selection/🟦️.ts";

test("anchored backend selection follows the neutral policy and SQLite oracle",()=>{
 const db=new Database(":memory:"),ajv=new Ajv({strict:false});ajv.addSchema(schema);const valid=ajv.compile({$ref:schema.$id+"#/definitions/AnchoredSelection"});
 try{for(const row of rows){const {selection,anchors,reuse}=row;expect(valid({selection,anchors,reuse}),row.id).toBe(true);let actual:string|null=null;try{actual=selectAnchoredNativeStorageBackendV1(selection,anchors,reuse).id;}catch{}
 const caps=(id:string)=>schema.definitions.Protocol.const.backends.find(x=>x.id===id)?.capabilities??[],platform=selection.platform,backend="backend" in selection?selection.backend:null,required="require" in selection?selection.require:[],fit=anchors.filter(id=>required.every(value=>caps(id).includes(value as never))),owner=anchors.length>1?(backend&&anchors.includes(backend)?backend:fit.find(id=>caps(id).includes("kernel-quota"))??fit[0]??null):anchors[0]??null,preferred=platform==="darwin"?"mounted-image":"directory-partition",compatible=required.every(value=>caps(owner??preferred).includes(value as never));
 const oracle=db.query("SELECT CASE WHEN :count > 1 AND :owner IS NULL OR (:owner = 'mounted-image' AND :platform <> 'darwin') OR (:reuse = 0 AND :owner IS NOT NULL AND ((:backend IS NOT NULL AND :backend <> :owner) OR :compatible = 0)) THEN NULL ELSE COALESCE(:owner,:backend,:preferred) END AS value").get({":count":anchors.length,":owner":owner,":platform":platform,":reuse":reuse?1:0,":backend":backend,":compatible":compatible?1:0,":preferred":preferred}) as {value:string|null};
 expect(actual,row.id).toBe(row.expect);expect(oracle.value,row.id).toBe(row.expect);}}finally{db.close();}
});
