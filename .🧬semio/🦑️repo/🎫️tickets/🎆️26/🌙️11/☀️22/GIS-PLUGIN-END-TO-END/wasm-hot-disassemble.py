from pathlib import Path
import mmap,sys
p=Path(".cache/b/p/m/browser/prototype/modules/🌍️gis/semio_hub_gis_component.core.wasm")
f=p.open("rb"); d=mmap.mmap(f.fileno(),0,access=mmap.ACCESS_READ)
def leb(pos,signed=False):
 value=0;shift=0
 while True:
  x=d[pos];pos+=1;value|=(x&127)<<shift;shift+=7
  if x<128:
   if signed and x&64:value-=1<<shift
   return value,pos
sections={};i=8
while i<len(d):
 key=d[i];size,j=leb(i+1);sections[key]=(j,size);i=j+size
names={0x00:"unreachable",0x01:"nop",0x02:"block",0x03:"loop",0x04:"if",0x05:"else",0x0b:"end",0x0c:"br",0x0d:"br_if",0x0e:"br_table",0x0f:"return",0x10:"call",0x11:"call_indirect",0x1a:"drop",0x1b:"select",0x20:"local.get",0x21:"local.set",0x22:"local.tee",0x23:"global.get",0x24:"global.set",0x28:"i32.load",0x29:"i64.load",0x2d:"i32.load8_u",0x2f:"i32.load16_u",0x36:"i32.store",0x37:"i64.store",0x3a:"i32.store8",0x3b:"i32.store16",0x41:"i32.const",0x42:"i64.const",0x45:"eqz",0x46:"eq",0x47:"ne",0x48:"lt_s",0x49:"lt_u",0x4a:"gt_s",0x4b:"gt_u",0x4c:"le_s",0x4d:"le_u",0x4e:"ge_s",0x4f:"ge_u",0x6a:"add",0x6b:"sub",0x6c:"mul",0x6d:"div_s",0x6e:"div_u",0x6f:"rem_s",0x70:"rem_u",0x71:"and",0x72:"or",0x73:"xor",0x74:"shl",0x75:"shr_s",0x76:"shr_u",0x77:"rotl",0x78:"rotr"}
want={int(x) for x in sys.argv[1:]};i,_=sections[10];count,i=leb(i)
for n in range(count):
 size,start=leb(i);end=start+size;idx=n+74
 if idx in want:
  print("FUNCTION",idx,"SIZE",size)
  local,i2=leb(start)
  for _ in range(local): c,i2=leb(i2);i2+=1
  while i2<end:
   off=i2-start;op=d[i2];i2+=1; args=[]
   if op in (2,3,4):v,i2=leb(i2,True);args=[v]
   elif op in (12,13,16,32,33,34,35,36,37,38):v,i2=leb(i2);args=[v]
   elif op==17:
    for _ in range(2):v,i2=leb(i2);args.append(v)
   elif op==14:
    count2,i2=leb(i2)
    for _ in range(count2+1):v,i2=leb(i2);args.append(v)
   elif 0x28<=op<=0x3e:
    for _ in range(2):v,i2=leb(i2);args.append(v)
   elif op in (0x41,0x42):v,i2=leb(i2,True);args=[v]
   elif op in (0x3f,0x40):v,i2=leb(i2);args=[v]
   elif op in (0x43,0x44):i2+=4 if op==0x43 else 8
   elif op==0xfc:
    v,i2=leb(i2);args=[v]
    for _ in range(2 if v in (8,10,12,14) else 1 if v in (9,11,13,15,16,17) else 0):v,i2=leb(i2);args.append(v)
   print(f"{off:5} {names.get(op,hex(op)):14} {' '.join(map(str,args))}")
 i=end
