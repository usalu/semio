import os,shutil,sys
B="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/"
here=os.path.dirname(os.path.abspath(__file__))
d=B+"🧪️tests/📉️shrink-verdict/";os.makedirs(d,exist_ok=True)
shutil.copy(here+"/vectors.json",d+"🔣️.json");shutil.copy(here+"/oracle.py",d+"🐍️.py");shutil.copy(here+"/test.ts",d+"🟦️.ts")
L=B+"🏗️composition/🌐️host/👷️slice-pool/🧱️limit/🟨️.mjs"
s=open(L).read()
s+='''
/** 📉 What a load does when its measured need outgrows its grant: shrink when the need (with `headroomBasisPoints`) is above what the host can ever give tracked work (`reachableMegabytes`), by one cut level per doubling it is over and never past the last level, instead of waiting for memory that will not be free; a host of unknown size or the last level never shrinks. The finished owners survive the restart in the owner checkpoint.
 * @see ../../../../../🧪️tests/📉️shrink-verdict/🟦️.ts */
export function sliceShrinkVerdictV1({needMegabytes=0,reachableMegabytes=Infinity,headroomBasisPoints=10000,level=0,levels=0}){
 const wanted=Math.ceil(needMegabytes*headroomBasisPoints/10000);
 if(!Number.isFinite(reachableMegabytes)||!(reachableMegabytes>0)||level>=levels||!(wanted>reachableMegabytes))return Object.freeze({shrink:false,level});
 return Object.freeze({shrink:true,level:Math.min(levels,level+Math.max(1,Math.ceil(Math.log2(wanted/reachableMegabytes))))});
}
'''
open(L,"w").write(s)
D=L[:-4]+".d.mts"
s=open(D).read()+"export function sliceShrinkVerdictV1(input:{needMegabytes?:number;reachableMegabytes?:number;headroomBasisPoints?:number;level?:number;levels?:number}):Readonly<{shrink:boolean;level:number}>;\n"
open(D,"w").write(s)
P=B+"🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs"
s=open(P).read()
s=s.replace("sliceWarmBookingV1,SLICE_WARM_SCOPE_SUFFIX_V1,","sliceWarmBookingV1,sliceShrinkVerdictV1,SLICE_WARM_SCOPE_SUFFIX_V1,",1)
old="   relieve(megabytes);\n   if(parked&&"
assert old in s
new="""   relieve(megabytes);
   {const verdict=sliceShrinkVerdictV1({needMegabytes:megabytes,reachableMegabytes:hostMegabytes>0?Math.min(sliceCeilingMegabytesV1({hostMegabytes,hostCapBasisPoints:elasticity.hostCapBasisPoints,maximumMegabytes:Infinity}),hostMegabytes-planGuard.reserveMegabytes):Infinity,headroomBasisPoints:elasticity.measuredBookingBasisPoints??11500,level:cut.level,levels:cutPolicy.levels});
    if(verdict.shrink&&megabytes>granted()){counters.overGrant++;finish(reject,Object.assign(new Error(Object.values(renderBothV1("host-slice-grant-unfundable",{peak:Math.round(megabytes),cap:Math.round(granted()),reason:"measured need above what the host can give tracked work"})).join("\\n")),{code:"plan-grant-unfundable",currentMegabytes:Math.round(megabytes),limitMegabytes:Math.round(granted()),shrinkLevel:verdict.level}));return;}}
   if(parked&&"""
s=s.replace(old,new,1)
old="level=Math.min(cutPolicy.levels,level+1);readmitMegabytes"
assert old in s
s=s.replace(old,"level=Math.min(cutPolicy.levels,Math.max(level+1,Number(error?.shrinkLevel)||0));readmitMegabytes",1)
open(P,"w").write(s)
print("applied")
