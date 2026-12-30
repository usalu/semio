"""🧺️ Builds `shared-generation-says-what-holds-stage` (one test file, directly on live): the case about a byte-identical door says the rule in force, a current command runs a door whose source still matches and captures anew once the source moved. Usage: python3 -I shared-generation-stage.py"""
import hashlib,json,os,shutil
R='/Users/ueli/Documents/semio/';S='/Users/ueli/.local/share/semio/shared-generation-says-what-holds-stage/'
P='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🧪️tests/🧺️shared-generation/🟦️.ts'
b=open(R+P,'rb').read();h=hashlib.sha256(b).hexdigest();t=b.decode()
def swap(old,new):
    global t
    assert t.count(old)==1,(t.count(old),old);t=t.replace(old,new)
swap('test("a current command recaptures a byte-identical door from before its start",','test("a current command runs a door whose source still matches, whatever its capture time, and captures anew once the source moved",')
swap(''' const before=Date.now();
 let doorCaptures=0;
 try{
  await startImplementationV1(''',''' const captured=readSealedReceiptV1(store,first.pointer.digest)?.capturedAtMs;
 let doorCaptures=0;
 const current=()=>startImplementationV1(''')
swap('''   return resolveSealedImplementationV1(root,store,{...options,signal:demand?.signal,current:demand?.current,commandStartedMs});
  }});
  expect(doorCaptures).toBe(1);
  expect(readSealedReceiptV1(store,first.pointer.digest)?.capturedAtMs).toBeGreaterThanOrEqual(before);
  expect(process.exitCode??0).toBe(0);
''','''   return resolveSealedImplementationV1(root,store,{...options,signal:demand?.signal,current:demand?.current,commandStartedMs});
  }});
 try{
  await current();
  expect(doorCaptures,"the source did not move, so nothing is captured").toBe(0);
  expect(readSealedPointerV1(store)?.digest).toBe(first.pointer.digest);
  expect(readSealedReceiptV1(store,first.pointer.digest)?.capturedAtMs).toBe(captured);
  expect(process.exitCode??0).toBe(0);
  setFixtureTreeV1(root,"B");
  const before=Date.now();
  await current();
  expect(doorCaptures,"the source moved, so the door is captured exactly once").toBe(1);
  const moved=readSealedPointerV1(store)!.digest;
  expect(moved).not.toBe(first.pointer.digest);
  expect(readSealedReceiptV1(store,moved)?.capturedAtMs).toBeGreaterThanOrEqual(before);
  expect(process.exitCode??0).toBe(0);
''')
swap('import{readSealedReceiptV1,sealedEntryOfV1}from"../../🟦️.ts";','import{readSealedPointerV1,readSealedReceiptV1,sealedEntryOfV1}from"../../🟦️.ts";')
shutil.rmtree(S,ignore_errors=True);os.makedirs(S+'base');os.makedirs(os.path.dirname(S+'tree/'+P))
open(S+'base/'+h,'wb').write(b);open(S+'tree/'+P,'w',encoding='utf8').write(t)
json.dump({"version":1,"id":"shared-generation-says-what-holds-stage","lane":"agent","title":"The shared generation law says what holds for a current command and a door whose source still matches","after":[],"bases":{P:h},"deletes":[]},open(S+'stage.json','w'),ensure_ascii=False,indent=2);print('1 file')
