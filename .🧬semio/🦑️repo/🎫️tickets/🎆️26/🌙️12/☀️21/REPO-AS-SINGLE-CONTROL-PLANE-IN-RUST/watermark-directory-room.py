"""Adds directory partitions to the room warnings, from the numbers their meter already published (fixed.dir, usage/usage.json).
Run from the checkout root once TypeScript below the framework may be saved again: python3 -I <this file> [--check]"""
import pathlib
import sys

W = pathlib.Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🚨️room-warnings")
pending = {}


def edit(path, old, new):
    text = pending.get(path) or path.read_text()
    assert text.count(old) == 1, (str(path), old[:60], text.count(old))
    pending[path] = text.replace(old, new)


code, texts, test = W / "🟦️.ts", W / "🔣️.json", W / "🧪️tests" / "🟦️.test.ts"
edit(code, 'import {statSync} from "node:fs";', 'import {readFileSync,statSync} from "node:fs";')
edit(code, "/** 🖼️ The room inside one attached build image. */", "/** 🖼️ The room of one capped build store: an attached image or a directory partition. */")
edit(code, "/** 📏️ Reads the room of every attached image of the cache ledger. Nothing is attached, grown, compacted or removed. */", """/** 📂️ The room a directory partition published: the cap of its anchor minus the bytes its meter counted last. Nothing is walked. */
function directoryRoomV1(directory:string):Readonly<{capacityBytes:number;freeBytes:number}>|undefined{
 const read=(...path:string[])=>JSON.parse(readFileSync(join(directory,...path),"utf8")) as Record<string,unknown>;
 const capacityBytes=read("fixed.dir").filesystemBytes,used=read("usage","usage.json").bytes;
 return typeof capacityBytes==="number"&&capacityBytes>0&&typeof used==="number"?{capacityBytes,freeBytes:Math.max(0,capacityBytes-used)}:undefined;
}

/** 📏️ Reads the room of every capped store of the cache ledger. Nothing is attached, grown, compacted or removed. */""")
edit(code, """  if(kind!=="fixed-image"&&kind!=="sparse-image")continue;
  try{
""", """  try{
   if(kind==="directory"){const room=directoryRoomV1(directory);if(room!==undefined)found.push({id,mount:directory,...room});continue;}
   if(kind!=="fixed-image"&&kind!=="sparse-image")continue;
""")
edit(texts, "Build image {id} at {mount}", "Build store {id} at {mount}")
edit(texts, "Build-Abbild {id} unter {mount}", "Build-Speicher {id} unter {mount}")
edit(test, 'import {join} from "node:path";\n', 'import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";\nimport {tmpdir} from "node:os";\nimport {join} from "node:path";\n')
edit(test, "import {diskImageRoomCommandV1,diskImageRoomVerdictV1,", "import {diskImageRoomCommandV1,diskImageRoomVerdictV1,measureDiskImageRoomV1,")
edit(test, 'test("the named command of every image', """test("a directory partition is judged by the numbers its meter published, without a walk",()=>{
 const workspace=mkdtempSync(join(tmpdir(),"room-")),store=join(workspace,".cache","b","d");
 try{
  mkdirSync(join(store,"usage"),{recursive:true});
  writeFileSync(join(store,"fixed.dir"),JSON.stringify({filesystemBytes:29176627200}));
  writeFileSync(join(store,"usage","usage.json"),JSON.stringify({bytes:28560691200}));
  const rooms=measureDiskImageRoomV1(workspace,{dependencies:{directory:".cache/b/d",capacityBytes:32*GIB}} as never);
  expect(rooms).toEqual([{id:"dependencies",mount:store,capacityBytes:29176627200,freeBytes:615936000}]);
  expect(diskImageRoomVerdictV1(rooms[0]!,"ok","en").level).toBe("hard");
  expect(diskImageRoomVerdictV1(rooms[0]!,"ok","en").line).toContain("`repo cache gc --area=dependencies`");
 }finally{rmSync(workspace,{recursive:true,force:true});}
});

test("the named command of every image""")
edit(code, ' if(id==="dependencies")return"repo cache gc --area=bun-cache";', ' if(id==="dependencies")return"repo cache gc --area=dependencies";')
edit(test, """  if(id==="dependencies")expect(cacheBunCacheNamedV1(args)).toBe(true);
  else expect(()=>cacheArgumentsV1(args),id).not.toThrow();
""", """  expect(()=>cacheArgumentsV1(args),id).not.toThrow();
""")
edit(test, 'import {cacheBunCacheNamedV1} from "../../../../🧹️cache-gc/📦️bun-cache/🟦️.ts";\n', '')
if "--check" not in sys.argv:
    for path, text in pending.items():
        path.write_text(text)
print("ok", len(pending), "files", "(checked only)" if "--check" in sys.argv else "written")
