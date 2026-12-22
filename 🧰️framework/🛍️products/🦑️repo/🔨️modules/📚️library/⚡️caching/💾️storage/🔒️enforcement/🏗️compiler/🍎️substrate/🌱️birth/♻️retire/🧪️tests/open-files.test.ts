import {expect,test} from "bun:test";
import {closeSync,mkdtempSync,openSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {compilerOpenFileArgumentsV1,realHolderPortsV1} from "../🫳️holders.ts";
import fixture from "./open-files.json";

test.skipIf(process.platform==="win32")("the open-file census asks a mounted image as a filesystem and a leftover as a tree",()=>{
 for(const row of fixture.rows)expect(compilerOpenFileArgumentsV1(row.directory,row.mounted),row.id).toEqual(row.arguments);
});

test.skipIf(process.platform==="win32")("the real census names a process holding a file below the directory",()=>{
 const directory=mkdtempSync(join(tmpdir(),"semio-open-files-")),descriptor=openSync(join(directory,"held"),"w");
 try{expect(realHolderPortsV1.openFiles(directory).map(row=>row.pid)).toContain(process.pid);}
 finally{closeSync(descriptor);rmSync(directory,{recursive:true,force:true});}
},60000);
