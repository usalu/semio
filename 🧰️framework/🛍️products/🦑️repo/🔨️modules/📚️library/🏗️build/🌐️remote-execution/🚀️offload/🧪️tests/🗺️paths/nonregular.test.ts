import {expect, test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdtempSync, rmSync, symlinkSync, writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join, resolve} from "node:path";
import {reachedFilesV1} from "../../🗺️paths/🟦️.ts";

test.skipIf(process.platform === "win32")("source closure rejects a fifo without blocking or caching an incomplete key", () => {
 const root=mkdtempSync(join(resolve(process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir()),"source-fifo-"));
 try {
  const entry=join(root,"lib.rs"), normal=join(root,"normal.rs"), link=join(root,"link.rs"), fifo=join(root,"pipe.rs");
  writeFileSync(normal,"pub fn ok() {}\n"); symlinkSync(normal,link); writeFileSync(entry,"include!(\"link.rs\");\n");
  expect(reachedFilesV1(entry)).toEqual([link]);
  const oracle=spawnSync("python3",["-I","-c","import os,stat,sys; os.mkfifo(sys.argv[1]); assert stat.S_ISFIFO(os.stat(sys.argv[1]).st_mode)",fifo],{encoding:"utf8",timeout:2000});
  expect(oracle.status,oracle.stderr).toBe(0);
  writeFileSync(entry,"include!(\"pipe.rs\");\n");
  const paths=new URL("../../🗺️paths/🟦️.ts",import.meta.url).href;
  const sources=new URL("../../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🔏️key/🔗️sources/🟦️.ts",import.meta.url).href;
  const script=`import {reachedFilesV1} from ${JSON.stringify(paths)}; import {unitSourcesV1} from ${JSON.stringify(sources)}; const e=${JSON.stringify(entry)}; console.log(JSON.stringify({closure:reachedFilesV1(e)??null,key:await unitSourcesV1(e,undefined,undefined,()=>"digest")}));`;
  const run=spawnSync(process.execPath,["-e",script],{encoding:"utf8",timeout:2000});
  expect(run.error?.message).toBeUndefined(); expect(run.status,run.stderr).toBe(0); expect(JSON.parse(run.stdout)).toEqual({closure:null,key:null});
 } finally { rmSync(root,{recursive:true,force:true}); }
});
