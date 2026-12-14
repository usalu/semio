import { strict as assert } from "node:assert";
import Ajv from "ajv";
import { Database } from "bun:sqlite";
import fixture from "./../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🧪️tests/pdf-cut.json" with {type:"json"};
import schema from "./../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🧬️schema/🔣️.json" with {type:"json"};
import {rootDevPlaygroundRequestV1} from "./../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/📨️playground-request/🟦️.ts";
const validate=new Ajv({strict:false}).compile({...schema.$defs.PlaygroundRequest,$defs:schema.$defs}),db=new Database(":memory:");
for(const row of fixture.cases){const digest=row.flag.startsWith("--source-cut=")?row.flag.slice(13):undefined;const expected=Boolean((db.query("select ?1='react' and ?2='prototype' and (?3='--source-cut' or (substr(?3,1,13)='--source-cut=' and length(substr(?3,14))=64 and substr(?3,14) not glob '*[^0-9a-f]*')) as accepted").get(row.renderer,row.profile,row.flag) as {accepted:number}).accepted);assert.equal(expected,row.accepted);assert.equal(Boolean(rootDevPlaygroundRequestV1(['dev','playground','stdio-pdf-1-7',row.renderer,row.profile,row.flag])),expected);assert.equal(Boolean(validate({variant:'stdio-pdf-1-7',renderer:row.renderer,profile:row.profile,sourceCut:true,...digest?{sourceCutDigest:digest}:{}})),expected);}
for(const tail of [['--source-cut=gis'],['--serve-existing','--source-cut'],['--published-emitter','a'.repeat(64)+':'+ 'b'.repeat(64)+':'+ 'c'.repeat(64),'--source-cut'],['--fresh-lane','--source-cut']])assert.equal(rootDevPlaygroundRequestV1(['dev','playground','stdio-pdf-1-7','react','prototype',...tail]),null);
db.close();console.log('PDF cut request oracle passed');
