import sys
H="/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/"
pairs=[
("📏️decision/🟦️.ts","limitMegabytes=Math.floor(Math.max(0,cap-hostInteractiveReserveMegabytesV1(policy,host))*policy.memory.budgetBasisPoints/10000),infeasible","limitMegabytes=Math.floor(cap*policy.memory.budgetBasisPoints/10000),infeasible"),
("📏️decision/🟦️.ts",'if(infeasible&&replaced===undefined&&!elastic&&!quiet){refuse("never");continue;}','if(minimum!==undefined&&leastMegabytes>limitMegabytes&&replaced===undefined&&!elastic&&!quiet){refuse("never");continue;}'),
("📏️decision/🟦️.ts","swapToleratedBasisPoints:number;backingBasisPoints?:number;maximumBasisPoints?:number}>;unitPeak","swapToleratedBasisPoints:number;maximumBasisPoints?:number}>;unitPeak"),
("📏️decision/🟦️.ts"," const swapped=rules.backingBasisPoints===undefined?Math.floor(Math.max(0,(host.swapUsedMegabytes??0)-Math.floor(host.totalMegabytes*rules.swapToleratedBasisPoints/10000))*rules.swapBasisPoints/10000):Math.max(0,hostBackingPressureMegabytesV1(host)-Math.floor(host.totalMegabytes*rules.backingBasisPoints/10000)),ceiling="," const swapped=Math.floor(Math.max(0,(host.swapUsedMegabytes??0)-Math.floor(host.totalMegabytes*rules.swapToleratedBasisPoints/10000))*rules.swapBasisPoints/10000),ceiling="),
("🛡️warden/🟦️.ts","backing=hostBackingPressureMegabytesV1(host),owned=","backing=compressed+swap,owned="),
("🛡️warden/🟦️.ts",'\nimport {hostBackingPressureMegabytesV1} from "../📏️decision/🟦️.ts";',''),
("📏️decision/🦀️.rs",'    let swapped=match rules.optional("backingBasisPoints"){Some(basis)=>(backing_pressure(host)-fraction(host.number("totalMegabytes"),basis).floor()).max(0.),None=>((host.number("swapUsedMegabytes")-fraction(host.number("totalMegabytes"),rules.number("swapToleratedBasisPoints")).floor()).max(0.)*rules.number("swapBasisPoints")/10_000.).floor()};','    let swapped=((host.number("swapUsedMegabytes")-fraction(host.number("totalMegabytes"),rules.number("swapToleratedBasisPoints")).floor()).max(0.)*rules.number("swapBasisPoints")/10_000.).floor();'),
("📏️decision/🎫️queue/🦀️.rs","    unmanaged:Number, unrealized:Number, reserve:Number,\n}","    unmanaged:Number, unrealized:Number,\n}"),
("📏️decision/🎫️queue/🦀️.rs","load,unmanaged,unrealized,reserve},active)","load,unmanaged,unrealized},active)"),
("📏️decision/🎫️queue/🦀️.rs","let limit=fraction((b.cap-b.reserve).max(0.),basis).floor();","let limit=fraction(b.cap,basis).floor();"),
("📏️decision/🎫️queue/🦀️.rs",'if infeasible&&replaced.is_none()&&!elastic&&!quiet{refuse(&mut state,turn,"never",max_bypasses);continue;}','if minimum.is_some()&&infeasible&&replaced.is_none()&&!elastic&&!quiet{refuse(&mut state,turn,"never",max_bypasses);continue;}'),
("📏️decision/📦️packages/🦀️rust/Cargo.toml",'\n[[test]]\nname = "never-fits"\npath = "../../../🧪️tests/🚫️never-fits/🦀️.rs"\n',''),
("📏️decision/📦️packages/🦀️rust/Cargo.toml",'\n[[test]]\nname = "backing-model"\npath = "../../../🧪️tests/🗜️backing-model/🦀️.rs"\n',''),
]
for f,new,old in pairs:
    t=open(H+f,encoding="utf-8").read()
    assert t.count(new)==1,(f,new[:60],t.count(new))
    open(H+f,"w",encoding="utf-8").write(t.replace(new,old))
print("reverted",len(pairs))
import json,os
for f,block in json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)),"blocks.json"),encoding="utf-8")).values():
    t=open(H+f,encoding="utf-8").read()
    assert t.count(block)==1,(f,block[:50],t.count(block))
    open(H+f,"w",encoding="utf-8").write(t.replace(block,""))
print("blocks removed")
