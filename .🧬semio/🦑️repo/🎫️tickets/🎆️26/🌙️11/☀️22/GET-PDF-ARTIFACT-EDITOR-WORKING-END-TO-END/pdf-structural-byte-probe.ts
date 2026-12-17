/** 🧪 Independently probes the registered PDF structural schema's byte values. */
import Ajv from "ajv";
import {readFile} from "node:fs/promises";
const file="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧬️schema/📸️snapshot/🔣️.json";
const schema=JSON.parse(await readFile(file,"utf8"));const ajv=new Ajv({strict:false});
const cases=[
 {name:"documentId",schema:schema.properties.documentId,array:[[0,255],[]],wire:["AP8=",""]},
 {name:"image",ref:"PdfImageBody",array:{kind:"samples",packed:[0,255]},wire:{kind:"samples",packed:"AP8="}},
 {name:"attachment",ref:"PdfEmbeddedFile",array:{id:"x",fileName:"x",data:[0,255]},wire:{id:"x",fileName:"x",data:"AP8="}},
 {name:"string",ref:"PdfObject",array:{kind:"str",value:[0,255]},wire:{kind:"str",value:"AP8="}},
 {name:"stream",ref:"PdfObject",array:{kind:"stream",dict:[],data:[0,255],filters:[]},wire:{kind:"stream",dict:[],data:"AP8=",filters:[]}},
 {name:"jbig2",ref:"PdfStreamFilter",array:{kind:"jbig2",globals:[0,255]},wire:{kind:"jbig2",globals:"AP8="}},
];
for(const c of cases){const validate=ajv.compile(c.ref?{$defs:schema.$defs,$ref:"#/$defs/"+c.ref}:{...c.schema,$defs:schema.$defs});const array=validate(c.array),wire=validate(c.wire);console.log(c.name,JSON.stringify({array,wire}));if(array!==false||wire!==true)throw Error(c.name);}
const ordinary=ajv.compile({$defs:schema.$defs,$ref:"#/$defs/PdfObject"});if(!ordinary({kind:"array",value:[{kind:"int",value:2}]}))throw Error("ordinary arrays must remain arrays");
