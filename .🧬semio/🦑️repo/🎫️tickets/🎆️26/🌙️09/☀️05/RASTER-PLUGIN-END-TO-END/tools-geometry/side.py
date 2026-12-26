import pathlib,difflib,sys,json,os
os.chdir(os.path.expanduser('~/semio-raster-l2p'))
done={}
def edit(rel,pairs):
    f=pathlib.Path(rel); old=f.read_text(encoding='utf-8') if rel not in done else done[rel][0]; new=done[rel][1] if rel in done else old
    for a,b in pairs:
        assert new.count(a)==1,(rel[-50:],a[:60],new.count(a)); new=new.replace(a,b)
    done[rel]=(old,new)
G='🧰️framework/🔨️modules/⏱️trace/🧮️memory/🎚️grant/'
S=pathlib.Path(G+'🧬️schema/🔣️.json').read_text(encoding='utf-8')
a='"deviceCeilingBytes": { "desktop": 2147483648, "tablet": 1073741824, "mobile": 536870912 }'
edit(G+'🧬️schema/🔣️.json',[(a,a+',\n    "shortSideMaximumPx": { "mobile": 743, "tablet": 1023 }')])
sj=json.loads(done[G+'🧬️schema/🔣️.json'][1])
extra=[]
def walk(node):
    if isinstance(node,dict):
        if node.get('required') and 'deviceCeilingBytes' in node.get('required',[]): extra.append(node)
        for v in node.values(): walk(v)
walk(sj)
assert not extra,'schema declares the const shape separately'
edit(G+'🟦️.ts',[('/** 🧮️ Bytes granted to a guest:','''/** 📱️ The device class memory is granted by, from the shorter side of the screen, so a phone held sideways stays a
 * phone; the screen, never the window, so a narrow desktop window is none. An unknown screen counts as a desktop. */
export function guestMemoryDeviceClassV1(screenWidth: number, screenHeight: number): GuestMemoryDeviceClassV1 {
  const side = Math.min(screenWidth, screenHeight), { mobile, tablet } = schema.const.shortSideMaximumPx;
  if (!Number.isFinite(side)) return "desktop";
  return side <= mobile ? "mobile" : side <= tablet ? "tablet" : "desktop";
}

/** 🧮️ Bytes granted to a guest:''')])
R='🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🛰️runtime-singletons/🟦️.ts'
edit(R,[('import { elementsSurfaceDeviceForWidth } from "../../../../../../../../🔨️modules/🖱️ui/📱️device/🟦️.ts";','import { guestMemoryDeviceClassV1 } from "../../../../../../../../🔨️modules/⏱️trace/🧮️memory/🎚️grant/🟦️.ts";'),
 ('memoryDevice: () => elementsSurfaceDeviceForWidth(globalThis.screen?.width ?? Number.NaN) });','memoryDevice: () => guestMemoryDeviceClassV1(globalThis.screen?.width ?? Number.NaN, globalThis.screen?.height ?? Number.NaN) });')]) if done.get(R) is None and pathlib.Path(R).read_text(encoding='utf-8').count('elementsSurfaceDeviceForWidth')==2 else sys.exit('other use of the width helper')
rows=[[390,844,"mobile"],[844,390,"mobile"],[932,430,"mobile"],[743,1133,"mobile"],[744,1133,"tablet"],[1133,744,"tablet"],[1366,1024,"desktop"],[1920,1080,"desktop"],[None,None,"desktop"]]
F=G+'🧫️fixtures/🖥️screens.json'
done[F]=('',json.dumps([{"width":w,"height":h,"device":d} for w,h,d in rows])+'\n')
done[G+'🧪️tests/screens.test.ts']=('','''/** 📱️ Which screens count as a phone, held either way. */
import { expect, test } from "bun:test";
import { guestMemoryDeviceClassV1 } from "../🟦️.ts";
import screens from "../🧫️fixtures/🖥️screens.json";

test("📱️ a phone held sideways stays a phone", () => {
  for (const { width, height, device } of screens) expect([width, height, guestMemoryDeviceClassV1(width ?? Number.NaN, height ?? Number.NaN)]).toEqual([width, height, device]);
});
''')
diff=''
for rel,(o,n) in done.items():
    p=pathlib.Path(rel); p.parent.mkdir(parents=True,exist_ok=True); p.write_text(n,encoding='utf-8')
    diff+=''.join(difflib.unified_diff(o.splitlines(True),n.splitlines(True),('a/'+rel) if o else '/dev/null','b/'+rel))
t=pathlib.Path(sys.argv[1])/'memory-follows-device-on-l2n-0507.patch'; t.write_text(t.read_text(encoding='utf-8')+diff,encoding='utf-8'); print('ok')
