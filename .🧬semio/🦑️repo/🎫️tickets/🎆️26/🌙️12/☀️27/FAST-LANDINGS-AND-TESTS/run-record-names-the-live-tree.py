"""🏗️ Builds `run-record-names-the-live-tree-stage` after `queue-waits-for-a-living-capture-stage`: every finisher of a run copies the live-tree note into `run.json`. Native change: not for a landing without a rebuilt launcher. Usage: python3 -I run-record-names-the-live-tree.py"""
import hashlib,json,os,shutil,sys
LIVE='/Users/ueli/Documents/semio/'
HOME=os.path.expanduser('~/.local/share/semio/')
BEFORE=HOME+'queue-waits-for-a-living-capture-stage/tree/'
STAGE=HOME+'run-record-names-the-live-tree-stage'
RUN='🧰️framework/🔨️modules/🏃️process/🏗️build/📜️run-record/'
NOTE='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🌳️live-tree/🟦️.ts'
texts,bases,sources={},{},{}

def load(path):
    if path not in texts:
        source=BEFORE+path if os.path.exists(BEFORE+path) else LIVE+path
        data=open(source,'rb').read();bases[path]=hashlib.sha256(data).hexdigest();sources[path]=source;texts[path]=data.decode()
    return texts[path]
def sub(path,old,new,count=1):
    text=load(path);found=text.count(old)
    if found!=count:sys.exit('%s: %r found %d times, wanted %d'%(path,old[:90],found,count))
    texts[path]=text.replace(old,new)
def add(path,text):
    if os.path.exists(LIVE+path) or os.path.exists(BEFORE+path):sys.exit(path+' exists')
    bases[path]=None;texts[path]=text

R=RUN+'🟦️.ts'
sub(R,'export type RunRecordV1=Readonly<{','/** 🌳️ Why a run was not bound to one consistent state of the sources: it read the live tree. */\nexport type RunLiveTreeV1=Readonly<{reason:string;detail?:string}>;\nexport type RunRecordV1=Readonly<{liveTree?:RunLiveTreeV1;')
sub(R,'function appendOutput(directory:string,','''const liveTreeV1=(directory:string):RunLiveTreeV1|undefined=>{try{const value=JSON.parse(readFileSync(join(directory,RUN_RECORD_POLICY_V1.liveTreeFile),"utf8")) as RunLiveTreeV1;return typeof value.reason==="string"?value:undefined;}catch{return undefined;}};

function appendOutput(directory:string,''')
sub(R,' const capture = finishPendingCapture(record.capture, "unsettled") ?? writers;\n writeRecord(directory,{...record,',' const capture = finishPendingCapture(record.capture, "unsettled") ?? writers,liveTree=liveTreeV1(directory);\n writeRecord(directory,{...record,...liveTree===undefined?{}:{liveTree},')
sub(R,' const settled:RunRecordV1={...record,',' const liveTree=liveTreeV1(directory),settled:RunRecordV1={...record,...liveTree===undefined?{}:{liveTree},')
Q=RUN+'🧬️schema/🔣️.json'
sub(Q,'"outputFile": "output.log",\n','"outputFile": "output.log",\n        "liveTreeFile": "live-tree.json",\n')
sub(Q,'"capture": { "$ref": "#/definitions/Capture" },\n        "firstFailure": {','"capture": { "$ref": "#/definitions/Capture" },\n        "liveTree": { "type": "object", "additionalProperties": false, "required": ["reason"], "properties": { "reason": { "enum": ["capture-failed", "capture-off", "no-base", "heavy-member", "digest"] }, "detail": { "type": "string" } } },\n        "firstFailure": {')
U=RUN+'🦀️.rs'
sub(U,'#[cfg(not(windows))]\nfn write_record(','''/// 🌳️ What the command noted when it read the live tree (`live-tree.json` beside the record), for the record of the finisher.
fn live_tree(directory: &Path) -> Option<Value> {
    serde_json::from_slice(&fs::read(directory.join(text(&policy()["liveTreeFile"]))).ok()?).ok()
}

#[cfg(not(windows))]
fn write_record(''')
sub(U,'        let _ = write_record(&self.directory, &self.record);\n        self.settled = true;','        if let Some(live) = live_tree(&self.directory) { self.record["liveTree"] = live; }\n        let _ = write_record(&self.directory, &self.record);\n        self.settled = true;')
sub(U,'    write_record(directory, &record).ok()?;\n    let messages = &SCHEMA["definitions"]["Messages"]["const"]["messages"];\n    let seconds','    if let Some(live) = live_tree(directory) { record["liveTree"] = live; }\n    write_record(directory, &record).ok()?;\n    let messages = &SCHEMA["definitions"]["Messages"]["const"]["messages"];\n    let seconds')

sub(NOTE,'export const SNAPSHOT_LIVE_TREE_FILE_V1="live-tree.json";','export const SNAPSHOT_LIVE_TREE_FILE_V1=RUN_RECORD_POLICY_V1.liveTreeFile;')

add(RUN+'🧪️tests/🌳️live-tree/🟦️.ts','''import {expect,test} from "bun:test";
import {mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import {finishRunDirectoryV1,readRunRecordV1,startRunV1} from "../../🟦️.ts";

test("the finisher of a run copies the live-tree note into its record, and a run without a note has no such field",()=>{
 const root=mkdtempSync(join(tmpdir(),"semio-live-record-"));
 try{
  const noted=startRunV1(root,{command:"repo cargo -- check"}),plain=startRunV1(root,{command:"repo cargo -- check"});
  writeFileSync(join(noted.directory,schema.definitions.Policy.const.liveTreeFile),JSON.stringify({reason:"capture-off"})+"\\n");
  finishRunDirectoryV1(noted.directory,{exitCode:0});finishRunDirectoryV1(plain.directory,{exitCode:0});
  expect(readRunRecordV1(noted.directory)?.liveTree).toEqual({reason:"capture-off"});
  expect(readRunRecordV1(plain.directory)!.liveTree).toBeUndefined();
 }finally{rmSync(root,{recursive:true,force:true});}
});
''')

shutil.rmtree(STAGE,ignore_errors=True)
for path,text in texts.items():
    target=os.path.join(STAGE,'tree',path);os.makedirs(os.path.dirname(target),exist_ok=True);open(target,'w').write(text)
os.makedirs(STAGE+'/base',exist_ok=True)
for path,digest in bases.items():
    if digest:shutil.copyfile(sources[path],STAGE+'/base/'+digest)
json.dump({"version":1,"id":"run-record-names-the-live-tree-stage","lane":"agent","title":"run.json names a run that read the live tree (native change, waits for a rebuilt launcher)","after":["queue-waits-for-a-living-capture-stage"],"bases":bases,"deletes":[]},open(STAGE+'/stage.json','w'),ensure_ascii=False,indent=1)
print(len(texts),'files')
