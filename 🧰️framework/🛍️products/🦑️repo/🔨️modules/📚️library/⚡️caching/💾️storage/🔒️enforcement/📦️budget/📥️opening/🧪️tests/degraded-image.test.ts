import {afterEach,expect,test} from "bun:test";
import {existsSync} from "node:fs";
import {join} from "node:path";
import {privateRepositoryWorkspaceV1} from "../../../../../../🧪️testing/🧫️private-repository/🟦️.ts";
import {repositoryPartitionBaseDirectoryV1} from "../../🟦️.ts";
import {pinHostFreeBytesForSizingV1} from "../../📐️elastic/🟦️.ts";

const GIB=1073741824,placement="SEMIO_RUST_PARTITION_DIRECTORY",previous=process.env[placement];
afterEach(()=>{pinHostFreeBytesForSizingV1(undefined);if(previous===undefined)delete process.env[placement];else process.env[placement]=previous;});

test("a host that cannot spare the rust cache image opens the partition on the plain directory backend and says so",async()=>{
 delete process.env[placement];
 const workspace=await privateRepositoryWorkspaceV1(),directory=repositoryPartitionBaseDirectoryV1(workspace.root,"rust"),written:string[]=[],write=process.stderr.write.bind(process.stderr);
 pinHostFreeBytesForSizingV1(24*GIB);
 process.stderr.write=((chunk:string|Uint8Array)=>{written.push(String(chunk));return true;}) as typeof process.stderr.write;
 try{await workspace.prepare("rust");}finally{process.stderr.write=write;}
 expect(existsSync(join(directory,"fixed.dir"))).toBe(true);
 expect(existsSync(join(directory,"fixed.dmg"))).toBe(false);
 const notice=written.join("");
 expect(notice).toContain('The host cannot spare the "rust" cache image');
 expect(notice).toContain('Der Wirt kann das Cache-Abbild "rust" nicht entbehren');
},170000);
