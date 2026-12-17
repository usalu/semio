/** 🪆️ Tests that images nested in a growing image detach first, deepest first, and that the list agrees with an independent Python oracle. */
import{expect,test}from"bun:test";
import{join}from"node:path";
import vector from"./🔣️.json" with {type:"json"};
import{detachNestedNativeImagesV1,nativeImageNestedDevicesV1}from"../../🟦️.ts";
test("nested devices agree with the oracle and detach deepest first",async()=>{
 const code="import json,re,sys\nv=json.load(sys.stdin);p=v['mount'].rstrip('/')+'/';f=[]\nfor l in v['output'].split('\\n'):\n m=re.match(r'^/dev/(disk\\d+)(?:s\\d+)* on (.+) \\(',l)\n if m and m.group(2).startswith(p) and '/dev/'+m.group(1) not in [d for d,_ in f]:f.append(('/dev/'+m.group(1),len(m.group(2).split('/'))))\nprint(json.dumps([d for d,_ in sorted(f,key=lambda e:-e[1])]))";
 const oracle=JSON.parse(Bun.spawnSync(["python3","-I","-c",code],{stdin:new TextEncoder().encode(JSON.stringify(vector))}).stdout.toString());
 expect(nativeImageNestedDevicesV1(vector.output,vector.mount)).toEqual(vector.devices);
 expect(oracle).toEqual(vector.devices);
 const calls:string[]=[];
 const detached=await detachNestedNativeImagesV1(async(program,args)=>{calls.push([program,...args].join(" "));return program==="/sbin/mount"?vector.output:"";},vector.mount);
 expect(detached).toEqual(vector.devices);
 expect(calls.slice(1)).toEqual(vector.devices.map(d=>"/usr/bin/hdiutil detach "+d));
 expect(vector.detach.en.length>0&&vector.detach.de.length>0).toBe(true);
});
