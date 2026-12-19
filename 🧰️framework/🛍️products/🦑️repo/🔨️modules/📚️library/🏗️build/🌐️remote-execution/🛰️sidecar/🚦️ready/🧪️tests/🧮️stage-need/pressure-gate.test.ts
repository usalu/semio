import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{fileURLToPath}from"node:url";
import{readyMemoryGateV1}from"../../🟦️.ts";
import fixture from"./pressure-gate.json"with{type:"json"};

/** 🚦️ Contract: one pressure reading is charged once; the floor raised by the signals and the learned peak together never exceed the share of the machine, equal to an independent Python reading of the declared policy.
 * @see ../../🟦️.ts (`readyMemoryGateV1`) */
test("the memory gate equals an independent Python reading of the floor and share policy",()=>{
 const code="import json,sys\nready=json.load(open(sys.argv[1],encoding='utf8'))['definitions']['Policy']['const']\nlift=ready['memoryFloorPressure']\nout=[]\nfor c in json.loads(sys.argv[2]):\n  t=c['total'];s=c['signals']\n  base=min(ready['memoryFloorMegabytes'],max(ready['memoryFloorMinimumMegabytes'],t*ready['memoryFloorShareBasisPoints']//10000))\n  points=(lift['criticalBasisPoints'] if s.get('pressure')=='critical' else lift['warnBasisPoints'] if s.get('pressure')=='warn' else 0)+(lift['swapOutBasisPoints'] if s.get('swapOut') else 0)+(lift['compressorBasisPoints'] if s.get('compressorGrowth') else 0)\n  floor=base+t*points//10000\n  need=min(c['learned'],max(0,t*ready['stageNeedShareBasisPoints']//10000-floor))\n  out.append({'ok':c['available'] is None or c['available']>=floor+need,'floorMegabytes':floor,'needMegabytes':need})\nprint(json.dumps(out))";
 const python=spawnSync("python3",["-I","-c",code,fileURLToPath(new URL("../../🧬️schema/🔣️.json",import.meta.url)),JSON.stringify(fixture.gates)],{encoding:"utf8"});
 const oracle=JSON.parse(python.stdout) as {ok:boolean;floorMegabytes:number;needMegabytes:number}[];
 fixture.gates.forEach((row,index)=>expect({...readyMemoryGateV1({totalMegabytes:row.total,availableMegabytes:row.available,learnedMegabytes:row.learned,signals:row.signals as never})},row.name).toEqual(oracle[index]!));
 expect(oracle.map(row=>row.ok)).toEqual([true,false,true,true,false,true,true]);
});
