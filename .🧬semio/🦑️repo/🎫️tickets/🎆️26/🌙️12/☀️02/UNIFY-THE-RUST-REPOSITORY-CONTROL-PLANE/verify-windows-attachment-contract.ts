import {strict as assert} from "node:assert";
import {constants} from "node:fs";
import {readFileSync} from "node:fs";
import {join,win32} from "node:path";
import Ajv from "ajv";
import {Database} from "bun:sqlite";

const framework="🧰️framework/🔨️modules";
const modePath=framework+"/📁️filesystem/📝️workspace/🪟️observed-mode/🧪️tests";
const pathProbe="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/📁️directory/🪟️windows/🧪️tests";
const ajv=new Ajv({strict:true});
function corpus(root:string){
 const read=(name:string)=>JSON.parse(readFileSync(join(process.cwd(),root,name,"🔣️.json"),"utf8"));
 const data=read("🧫️fixtures");
 assert(ajv.compile(read("🧬️schema"))(data));
 return data;
}
const sql=new Database(":memory:");
try {
 const modes=corpus(modePath).modes;
 const paths=corpus(pathProbe).paths;
 const stat=sql.query("select (?1 & 1024) != 0 reparse, (case when (?1 & 16) != 0 then ?2 else ?3 end) + (case when (?1 & 1) != 0 then 292 else 438 end) as mode");
 for(const row of modes){
  const decoded=stat.get(row.attributes,constants.S_IFDIR,constants.S_IFREG) as {reparse:number;mode:number};
  assert.equal(Boolean(decoded.reparse),row.reparse);
  assert.equal(decoded.reparse?null:decoded.mode,row.mode);
 }
 for(const row of paths){
  const transform=(physical:string)=>{
   const long=physical.startsWith("\\\\?\\");
   const body=long?physical.slice(4):physical;
   const source=long&&body.startsWith("UNC\\")?"\\\\"+body.slice(4):body;
   if(/^(?:\\\\[^\?\.\\][^\\]*\\[^\\]+\\|[a-z]:\\)/i.test(source)&&win32.isAbsolute(source))return win32.normalize(source);
  };
  assert.equal(transform(row.physical)===row.expected,row.matched,row.physical);
 }
 console.log(JSON.stringify({version:1,windowsModeCases:modes.length,windowsPathCases:paths.length,independent:true}));
}finally{sql.close();}
