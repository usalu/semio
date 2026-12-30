/** 📥 Correlates a stock Firefox native download and verifies its exact IFC bytes. */
import assert from "node:assert/strict";
import {readFile,readdir,realpath} from "node:fs/promises";
import {join} from "node:path";

export async function captureExactIfc({context,click,downloadEvents,downloads,pause,input}) {
  const before=new Set(await readdir(downloads));
  const offset=downloadEvents.length;
  await click("export");
  let completed;
  for(let attempt=0;attempt<150&&!completed;attempt++){
    const events=downloadEvents.slice(offset);
    const began=events.find(event=>event.method==="browsingContext.downloadWillBegin"&&event.params.context===context);
    if(began) completed=events.find(event=>event.method==="browsingContext.downloadEnd"&&event.params.context===context&&event.params.download===began.params.download);
    if(!completed) await pause(100);
  }
  assert.equal(completed?.params.status,"complete");
  const files=(await readdir(downloads)).filter(name=>name.endsWith(".ifc")&&!before.has(name));
  assert.equal(files.length,1);
  const result=join(downloads,files[0]);
  if(completed.params.filepath)assert.equal(await realpath(completed.params.filepath),await realpath(result));
  const data=await readFile(result);
  if(input!==undefined)assert.deepEqual(data,input);
  return data;
}
