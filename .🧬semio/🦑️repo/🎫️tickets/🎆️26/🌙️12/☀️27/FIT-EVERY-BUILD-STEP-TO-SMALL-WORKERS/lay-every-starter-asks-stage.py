"""🧱 Lays the stage `every-graph-read-starter-asks-the-switch-stage` (one new test with its case file) beside `the-owner-pool-asks-the-refresh-switch-stage`, without which it is red. usage, from the checkout root: python3 -I lay-every-starter-asks-stage.py"""
import json,os,shutil,sys
NAME="every-graph-read-starter-asks-the-switch-stage";S=os.path.expanduser("~/.local/share/semio/"+NAME)
D="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🕸️graph/🔄️refresh/🧪️tests/🚪️starters/"
new={D+"🔣️.json":'''{
  "call": "inferGraphReadV1(",
  "switch": "graphRefreshesItselfV1",
  "owner": "🌐️remote-execution/🛰️sidecar/🕸️graph/🔭️read/🟦️.ts",
  "starters": [
    "🌐️remote-execution/🛰️sidecar/🏊️pool/🟦️.ts",
    "🌐️remote-execution/🛰️sidecar/🕸️graph/🟦️.ts"
  ]
}
''',D+"🟦️.ts":'''/** 🚪️ Contract: every module that can start a whole graph read is listed here and asks the declared switch, so a new starter is noticed before it starts reads nobody asked for.
 * @see ../../🟦️.ts */
import{expect,test}from"bun:test";
import{join}from"node:path";
import{fileURLToPath}from"node:url";
import fixture from"./🔣️.json"with{type:"json"};

const build=fileURLToPath(new URL("../../../../../../",import.meta.url));

test("every starter of a whole graph read is known and asks the switch",async()=>{
 const starters:string[]=[],silent:string[]=[];
 for await(const found of new Bun.Glob("**/*.{ts,mjs}").scan({cwd:build,dot:true})){
  const path=found.split("\\\\").join("/");
  if(path.includes("🧪️tests/")||path===fixture.owner)continue;
  const text=await Bun.file(join(build,found)).text();
  if(!text.includes(fixture.call))continue;
  starters.push(path);if(!text.includes(fixture.switch))silent.push(path);
 }
 expect(starters.sort()).toEqual([...fixture.starters].sort());
 expect(silent).toEqual([]);
},60000);
'''}
if os.path.exists(S):
 if json.load(open(S+"/stage.json"))["id"]!=NAME:sys.exit("other stage")
 shutil.rmtree(S)
for path,text in new.items():
 if os.path.exists(path):sys.exit("exists on live: "+path)
 os.makedirs(os.path.dirname(S+"/tree/"+path),exist_ok=True);open(S+"/tree/"+path,"w",encoding="utf8").write(text)
json.dump({"version":1,"id":NAME,"lane":"agent","title":"Every starter of a whole graph read is listed and asks the switch","after":["the-owner-pool-asks-the-refresh-switch-stage"],"bases":{p:None for p in new},"deletes":[]},open(S+"/stage.json","w"),ensure_ascii=False,indent=1);print(max(map(len,new)),S)
