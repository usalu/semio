import json,sys
M=0xffffffff
def u(n):
    o=[]
    while True:
        b=n&127;n>>=7
        if n==0:o.append(b);return o
        o.append(b|128)
def s(n):
    o=[]
    while True:
        b=n&127;n>>=7
        if (n==0 and not b&64) or (n==-1 and b&64):o.append(b);return o
        o.append(b|128)
def g(i):return [0x20]+u(i)
def st(i):return [0x21]+u(i)
def te(i):return [0x22]+u(i)
def c(v):return [0x41]+s(v)
ADD,SUB,MUL,AND,XOR,SHL,EQZ,GE_S,LT_U=[0x6a],[0x6b],[0x6c],[0x71],[0x73],[0x74],[0x45],[0x4e],[0x49]
END,ELSE,RET,SELECT=[0x0b],[0x05],[0x0f],[0x1b]
def call(i):return [0x10]+u(i)
def i64c(v):return [0x42]+s(v)
def calli(t,tb):return [0x11]+u(t)+u(tb)
def br(d):return [0x0c]+u(d)
def br_if(d):return [0x0d]+u(d)
def table(ls,d):return [0x0e]+u(len(ls))+sum([u(x) for x in ls],[])+u(d)
def blk(t,*b):return [0x02,t]+sum(b,[])+END
def lp(t,*b):return [0x03,t]+sum(b,[])+END
def iff(t,*b):return [0x04,t]+sum(b,[])+END
def ife(t,a,b):return [0x04,t]+a+ELSE+b+END
def cat(*b):return sum(b,[])
f2=((2,0x7f),cat(
  lp(0x40,g(2),g(1),ADD,st(2),g(1),c(1),ADD,te(1),c(5),LT_U,br_if(0)),
  g(0),g(2),ADD,
  lp(0,c(3),ADD,te(1),g(1),c(40),LT_U,br_if(0)),
  g(1),c(255),AND,ADD))
b3=blk(0x40,g(0),c(3),AND,table([0,1],2))
b2=blk(0x40,b3,g(1),c(7),ADD,br(2))
b1=blk(0x40,b2,g(1),g(0),MUL,c(5),ADD,br(1))
b0=blk(0x7f,b1,g(1),c(1),SHL,g(0),XOR)
f1=((1,0x7f),cat(b0,te(2),g(2),c(0x55),XOR,g(0),c(1),AND,SELECT,
  te(2),c(8),AND,ife(0x7f,cat(g(2),c(1),calli(0,0)),cat(g(2),c(3),MUL)),
  te(2),EQZ,iff(0x40,c(99),RET),g(2)))
K=0x9e3779b97f4a7c15-(1<<64)
mem=cat(
  g(2),c(31),AND,c(4),SHL,g(1),c(255),AND,c(16),[0xfc]+u(11)+[0],
  c(512),g(2),c(15),AND,c(3),SHL,ADD,g(2),c(31),AND,c(4),SHL,c(8),[0xfc]+u(10)+[0,0],
  c(512),g(2),c(15),AND,c(3),SHL,ADD,[0x29,3,0],[0x22,3],i64c(K),[0x7e],i64c(13),[0x89],g(3),[0x85],[0x22,3],i64c(31),[0x88],[0xa7],g(1),ADD,st(1),
  g(3),i64c(1000),[0x54],g(1),ADD,st(1))
f0=((2,0x7f,1,0x7e),cat(blk(0x40,lp(0x40,g(2),g(0),GE_S,br_if(1),g(1),g(2),g(1),call(1),ADD,st(1),mem,g(2),c(1),ADD,st(2),br(0))),g(1)))
def section(i,b):return [i]+u(len(b))+b
def vec(items):return u(len(items))+sum(items,[])
types=section(1,vec([[0x60,1,0x7f,1,0x7f],[0x60,2,0x7f,0x7f,1,0x7f]]))
funcs=section(3,vec([[0],[1],[0]]))
memories=section(5,vec([[0,1]]))
tables=section(4,vec([[0x70,0,2]]))
elements=section(9,vec([[0,0x41,0,0x0b]+vec([u(2),u(2)])]))
exports=section(7,vec([u(4)+list(b"work")+[0]+u(0)]))
def code(f):
    d,b=f;body=u(len(d)//2)+sum([u(d[i])+[d[i+1]] for i in range(0,len(d),2)],[])+b+END
    return u(len(body))+body
codes=section(10,vec([code(f0),code(f1),code(f2)]))
module=bytes([0,0x61,0x73,0x6d,1,0,0,0]+types+funcs+tables+memories+exports+elements+codes)
def sx(v):return v-(1<<32) if v&0x80000000 else v
def ref2(x):
    c_=0;s_=0
    while True:
        s_=(s_+c_)&M;c_=(c_+1)&M
        if not c_<5:break
    v=(x+s_)&M
    while True:
        v=(v+3)&M;c_=v
        if not c_<40:break
    return (v+(c_&255))&M
def ref1(i,acc):
    k=i&3
    r=(acc+7)&M if k==0 else (acc*i+5)&M if k==1 else (((acc<<1)&M)^i)&M
    sel=r if i&1 else r^0x55
    v=ref2(sel) if sel&8 else (sel*3)&M
    return 99 if v==0 else v
M64=(1<<64)-1
def ref0(n):
    acc=0;i=0;mem=bytearray(65536)
    while not sx(i)>=sx(n):
        acc=(acc+ref1(i,acc))&M
        to=(i&31)<<4;mem[to:to+16]=bytes([acc&255])*16
        dest=512+((i&15)<<3);src=(i&31)<<4;mem[dest:dest+8]=bytes(mem[src:src+8])
        v=int.from_bytes(mem[dest:dest+8],'little')
        m=(v*(K&M64))&M64;r=((m<<13)|(m>>51))&M64;x=r^v
        acc=(acc+((x>>31)&M))&M
        acc=(acc+(1 if x<1000 else 0))&M
        i+=1
    return acc
cases=[{"argument":n,"expected":sx(ref0(n))} for n in (0,1,2,3,7,40,500)]
print(json.dumps({"version":1,"description":"Structured control, calls and returns: nested typed blocks, br_table, br_if, select, if/else with results, a looping label with a parameter, return from inside an if, and calls and indirect calls into functions with locals, memory.fill and memory.copy, and i64 arithmetic, rotation and comparison. Any engine runs moduleHex export 'work' with each case argument and answers its expected value; the interpreter must post the same fuel whatever the call granularity.","moduleHex":module.hex(),"export":"work","cases":cases},indent=2))
