import sys
sys.path.insert(0,sys.argv[1])
from wasmstack import parse,leb,sleb
from name import describe
m,imports,code,_=parse(sys.argv[2])
N={0x00:'unreachable',0x01:'nop',0x02:'block',0x03:'loop',0x04:'if',0x05:'else',0x0b:'end',0x0c:'br',0x0d:'br_if',0x0e:'br_table',0x0f:'return',0x10:'call',0x11:'call_indirect',0x1a:'drop',0x1b:'select',0x20:'local.get',0x21:'local.set',0x22:'local.tee',0x23:'global.get',0x24:'global.set',0x41:'i32.const',0x42:'i64.const',0x6a:'i32.add',0x6b:'i32.sub',0x45:'i32.eqz',0x46:'i32.eq',0x47:'i32.ne',0x49:'i32.lt_u',0x4b:'i32.gt_u',0x71:'i32.and',0x72:'i32.or',0x6c:'i32.mul',0x74:'i32.shl',0x76:'i32.shr_u'}
M={0x28:'i32.load',0x29:'i64.load',0x2d:'i32.load8_u',0x2f:'i32.load16_u',0x36:'i32.store',0x37:'i64.store',0x3a:'i32.store8',0x3b:'i32.store16',0x2c:'i32.load8_s',0x2e:'i32.load16_s',0x35:'i64.load32_u',0x31:'i64.load8_u',0x33:'i64.load16_u',0x3e:'i64.store32',0x3c:'i64.store8',0x2b:'f64.load',0x39:'f64.store',0x2a:'f32.load',0x38:'f32.store'}
def dis(fn,mark=None,context=None):
    s,e=code[fn-imports];q=s;n,q=leb(m,q);locs=[]
    for _ in range(n):c,q=leb(m,q);locs.append((c,m[q]));q+=1
    out=[]
    while q<e:
        at=q;op=m[q];q+=1;a=''
        if op in(2,3,4):
            if m[q]in(0x40,0x7f,0x7e,0x7d,0x7c,0x7b,0x70,0x6f):q+=1
            else:_,q=sleb(m,q)
        elif op in(0x0c,0x0d,0x10,0x20,0x21,0x22,0x23,0x24):v,q=leb(m,q);a=v
        elif op==0x0e:
            c,q=leb(m,q)
            t=[]
            for _ in range(c+1):v,q=leb(m,q);t.append(v)
            a=t[:8]
        elif op==0x11:t,q=leb(m,q);_,q=leb(m,q);a='type %d'%t
        elif op in(0x41,0x42):v,q=sleb(m,q);a=v
        elif op==0x43:q+=4
        elif op==0x44:q+=8
        elif op==0x1c:c,q=leb(m,q);q+=c
        elif 0x28<=op<=0x3e:al,q=leb(m,q);off,q=leb(m,q);a='+%d'%off
        elif op in(0x3f,0x40):q+=1
        elif op==0xfc:
            sub,q=leb(m,q);a='fc %d'%sub
            if sub==10:q+=2
            elif sub==11:q+=1
            elif sub==8:_,q=leb(m,q);q+=1
            elif sub==9:_,q=leb(m,q)
        elif op==0xfd:
            sub,q=leb(m,q);a='simd %d'%sub
            if sub<=11 or sub in(92,93):_,q=leb(m,q);_,q=leb(m,q)
            elif sub in(12,13):q+=16
            elif 21<=sub<=34:q+=1
            elif 84<=sub<=91:_,q=leb(m,q);_,q=leb(m,q);q+=1
        out.append((at-s,N.get(op) or M.get(op) or hex(op),a))
    return locs,out
if __name__=="__main__":
    fn=int(sys.argv[3]);mark=int(sys.argv[4]) if len(sys.argv)>4 else None;span=int(sys.argv[5]) if len(sys.argv)>5 else 40
    locs,out=dis(fn)
    i=next((k for k,(o,_,_) in enumerate(out) if mark is not None and o>=mark),len(out))
    print("fn",fn,"locals",locs,describe(fn,3)[0])
    for o,op,a in out[max(0,i-span):i+4]:print(" ",o,op,a,"<--" if mark==o else "")
