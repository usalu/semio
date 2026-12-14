import {expect,test} from "bun:test";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {compileJsonSchemaSubset} from "../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {testPythonV1} from "../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {readStatfsSyncV1,statfsFreeBytesOfRowV1,statfsFreeBytesSyncV1,statfsReaderFileV1,statfsVolumeBytesOfRowV1,statfsVolumeBytesSyncV1} from "../🟨️.mjs";
import schema from "../🧬️schema/🔣️.json";
import fixture from "./🧫️fixtures/🔣️.json";

const python=():string=>{const found=testPythonV1()??Bun.which("python3")??Bun.which("python");if(!found)throw Error("Independent Python oracle required");return found;};
const ask=(program:string,...args:string[]):unknown=>{const run=Bun.spawnSync([python(),"-I","-c",program,...args],{stdout:"pipe",stderr:"pipe"});if(run.exitCode!==0)throw Error(run.stderr.toString());return JSON.parse(run.stdout.toString());};

test("the fixture is closed by its schema and every row is derived as the independent Python arithmetic derives it",()=>{
 expect(compileJsonSchemaSubset({$ref:"#/definitions/Fixture"},schema).validate(fixture)).toEqual([]);
 const program="import json,sys\nout=[]\nfor c in json.loads(sys.argv[1]):\n r=c['row'];v=r['blocks']*r['bsize']\n out.append([r['bavail']*r['bsize'],v,v-r['bfree']*r['bsize']])\nprint(json.dumps(out))";
 const independent=ask(program,JSON.stringify(fixture.cases)) as number[][];
 fixture.cases.forEach((row,index)=>{
  const volume=statfsVolumeBytesOfRowV1(row.row);
  expect<unknown>([statfsFreeBytesOfRowV1(row.row),volume.volumeBytes,volume.usedBytes],row.name).toEqual([row.freeBytes,row.volumeBytes,row.usedBytes]);
  expect<unknown>(independent[index],row.name).toEqual([row.freeBytes,row.volumeBytes,row.usedBytes]);
  expect(statfsFreeBytesOfRowV1({bsize:BigInt(row.row.bsize),bavail:BigInt(row.row.bavail)}),row.name).toBe(row.freeBytes);
 });
});

test("the byte answers of a real directory equal the independent Python statvfs reading and a missing path throws",()=>{
 const base=mkdtempSync(join(tmpdir(),"statfs-reader-"));
 try{
  const [free,volume,used]=ask("import json,os,sys\ns=os.statvfs(sys.argv[1])\nprint(json.dumps([s.f_bavail*s.f_frsize,s.f_blocks*s.f_frsize,(s.f_blocks-s.f_bfree)*s.f_frsize]))",base) as number[];
  expect(Math.abs(statfsFreeBytesSyncV1(base)-free)).toBeLessThan(2**31);
  const actual=statfsVolumeBytesSyncV1(base);
  expect(Math.abs(actual.volumeBytes-volume)/volume).toBeLessThan(0.01);expect(Math.abs(actual.usedBytes-used)).toBeLessThan(2**31);
  expect(typeof readStatfsSyncV1(base,{bigint:true}).bsize).toBe("bigint");expect(typeof readStatfsSyncV1(base).bsize).toBe("number");
  expect(()=>statfsFreeBytesSyncV1(join(base,"missing"))).toThrow();
  expect(statfsReaderFileV1.endsWith("🟨️.mjs")).toBe(true);
 }finally{rmSync(base,{recursive:true,force:true});}
});
