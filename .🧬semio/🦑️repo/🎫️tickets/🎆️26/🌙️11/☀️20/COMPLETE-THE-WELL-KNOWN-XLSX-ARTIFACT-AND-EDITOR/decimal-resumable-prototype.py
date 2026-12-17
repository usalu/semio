# Exact resumable decimal-to-binary64 reference prototype; test infrastructure only.
import struct
BASE=1<<32
MASK=BASE-1
MAX_FINITE=0x7fefffffffffffff
MAX_DIGITS=1152

def mul_add(a, factor, digit):
    carry=digit
    for i in range(len(a)):
        value=a[i]*factor+carry
        a[i]=value&MASK
        carry=value>>32
        yield ('limb-write',1,4)
    while carry:
        a.append(carry&MASK)
        carry >>= 32
        yield ('limb-append',1,4)

def coefficient(digits):
    a=[0]
    yield ('limb-birth',1,4)
    for digit in digits:
        yield from mul_add(a,10,digit-48)
    return a

def rational(digits, scientific, sticky=False):
    c=yield from coefficient(digits)
    q=scientific-len(digits)+1
    if sticky:
        yield from mul_add(c,10,1)
        q-=1
    if q>=0:
        for _ in range(q):
            yield from mul_add(c,5,0)
        d=[1]
        yield ('limb-birth',1,4)
    else:
        d=[1]
        yield ('limb-birth',1,4)
        for _ in range(-q):
            yield from mul_add(d,5,0)
    return c,d,q

def mul_u64(a,value):
    parts=[value&MASK,value>>32]
    assert parts[1]<=MASK
    out=[]
    for _ in range(len(a)+2):
        out.append(0)
        yield ('product-birth',1,4)
    for i in range(len(a)):
        carry=0
        for j in range(2):
            v=out[i+j]+a[i]*parts[j]+carry
            assert v<1<<64
            out[i+j]=v&MASK
            carry=v>>32
            yield ('product-limb',1,4)
        assert out[i+2]==0
        out[i+2]=carry
        yield ('product-carry',1,4)
    while len(out)>1 and out[-1]==0:
        out.pop()
        yield ('product-trim',1,4)
    return out

def shifted_limb(a,shift,i):
    words,rem=divmod(shift,32)
    k=i-words
    low=(a[k]<<rem)&MASK if 0<=k<len(a) else 0
    high=(a[k-1]>>(32-rem)) if rem and 0<=k-1<len(a) else 0
    return low|high

def compare_shift(a,ashift,b,bshift):
    abits=(len(a)-1)*32+a[-1].bit_length()+ashift if a[-1] else 0
    bbits=(len(b)-1)*32+b[-1].bit_length()+bshift if b[-1] else 0
    yield ('compare-length',1,0)
    if abits!=bbits:
        return 1 if abits>bbits else -1
    for i in range((abits+31)//32-1,-1,-1):
        x=shifted_limb(a,ashift,i)
        y=shifted_limb(b,bshift,i)
        yield ('compare-limb',1,0)
        if x!=y:return 1 if x>y else -1
    return 0

def compare_dyadic(r,m,e):
    c,d,q=r
    if m==0:
        yield ('zero-check',1,0)
        return 0 if len(c)==1 and c[0]==0 else 1
    product=yield from mul_u64(d,m)
    common=min(q,e)
    result=yield from compare_shift(c,q-common,product,e-common)
    while product:
        product.pop()
        yield ('product-retire',1,4)
    return result

def value(bits):
    exp=(bits>>52)&0x7ff
    frac=bits&((1<<52)-1)
    return (frac,-1074) if exp==0 else ((1<<52)|frac,exp-1075)

def floor_bits(r):
    lo=0
    hi=MAX_FINITE
    while lo<hi:
        mid=(lo+hi+1)//2
        m,e=value(mid)
        cmp=yield from compare_dyadic(r,m,e)
        if cmp>=0:lo=mid
        else:hi=mid-1
        yield ('search-step',1,8)
    return lo

def midpoint(bits):
    m1,e1=value(bits)
    m2,e2=(1<<52,972) if bits==MAX_FINITE else value(bits+1)
    e=min(e1,e2)
    return (m1<<(e1-e))+(m2<<(e2-e)),e-1

def convert(digits,scientific,sticky=False,negative=False):
    assert 1<=len(digits)<=MAX_DIGITS and digits[0]!=48 and all(48<=d<=57 for d in digits)
    if scientific < -324:
        yield ('tiny',1,0)
        return (int(negative)<<63),{'narrowed':True,'fallback':False}
    if scientific > 308:
        yield ('overflow',1,0)
        return None,{'narrowed':True,'fallback':False}
    prefix=digits[:19]
    low_r=yield from rational(prefix,scientific)
    lower=yield from floor_bits(low_r)
    prefix_upper=yield from coefficient(prefix)
    yield from mul_add(prefix_upper,1,1)
    upper_r=(prefix_upper,low_r[1],low_r[2])
    if lower>=MAX_FINITE-1:
        narrow=True
    else:
        m,e=value(lower+2)
        narrow=(yield from compare_dyadic(upper_r,m,e))<=0
    full=yield from rational(digits,scientific,sticky)
    if narrow:
        low=lower
        if low<MAX_FINITE:
            m,e=value(low+1)
            if (yield from compare_dyadic(full,m,e))>=0:low+=1
    else:
        low=yield from floor_bits(full)
    m,e=midpoint(low)
    side=yield from compare_dyadic(full,m,e)
    rounded=low+(side>0 or (side==0 and low&1))
    result=None if rounded>MAX_FINITE else rounded|(int(negative)<<63)
    for owner in (full[0],full[1],low_r[0],low_r[1],prefix_upper):
        while owner:
            owner.pop()
            yield ('limb-retire',1,4)
    return result,{'narrowed':narrow,'fallback':not narrow}

class Cursor:
    def __init__(self,*args):
        self.gen=convert(*args)
        self.result=None
        self.done=False
        self.steps=0
        self.max_work=0
        self.max_copy=0
    def advance(self,work,copy):
        if self.done:return True
        if work<1 or copy<8:return False
        try:
            kind,w,c=next(self.gen)
            assert w<=work and c<=copy
            self.steps+=1
            self.max_work=max(self.max_work,w)
            self.max_copy=max(self.max_copy,c)
        except StopIteration as done:
            self.result=done.value
            self.done=True
        return self.done

def bits(value):
    return struct.unpack('>Q',struct.pack('>d',value))[0]
