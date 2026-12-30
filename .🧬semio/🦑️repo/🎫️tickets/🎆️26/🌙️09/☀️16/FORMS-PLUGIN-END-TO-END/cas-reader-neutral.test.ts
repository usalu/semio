import {test,expect} from "bun:test";
import {mkdtempSync,mkdirSync,writeFileSync,rmSync,readFileSync} from "node:fs";
import {join} from "node:path";
import {casReaderReadsPackedV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗄️cas/🗜️packed/🎓️reader/🟦️.ts";
import layout from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🏠️machine-state/🧬️schema/📍️install-layout.json" with {type:"json"};
const fixture=JSON.parse(readFileSync(join(import.meta.dir,"cas-reader-neutral.json"),"utf8"));
test("only a valid installed packed reader enables packed objects",()=>{
 const home=mkdtempSync(join(import.meta.dir,"🗑️generated","cas-reader-"));
 try {
  const root=join(home,...layout.unixReceiptDirectory),generation=join(root,"g",fixture.generation);
  mkdirSync(generation,{recursive:true});
  for(const row of fixture.cases){
   const current=join(root,"current.json"),formats=join(generation,"store-formats.json");
   rmSync(current,{force:true});rmSync(formats,{force:true});
   if(row.current)writeFileSync(current,JSON.stringify(row.current));
   if(row.formats)writeFileSync(formats,JSON.stringify(row.formats));
   expect(casReaderReadsPackedV1({SEMIO_REPO_INSTALL_HOME:home},"linux")).toBe(row.expected);
  }
 } finally {rmSync(home,{recursive:true,force:true});}
});
