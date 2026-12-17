import importlib.util, math, struct, random, json
from decimal import Decimal
from pathlib import Path
path=Path(__file__).with_name('decimal-resumable-prototype.py')
spec=importlib.util.spec_from_file_location('prototype',path)
p=importlib.util.module_from_spec(spec);spec.loader.exec_module(p)

def exact_decimal(m,e,offset):
    if e>=0:c=m<<e;q=0
    else:c=m*5**(-e);q=e
    return f'{c*100+offset}e{q-2}'

def input_parts(text):
    x=Decimal(text); sign,digits,exp=x.as_tuple(); ds=''.join(map(str,digits)).lstrip('0')
    if not ds:return None
    sci=len(ds)+exp-1
    kept=ds[:p.MAX_DIGITS];tail=any(x!='0' for x in ds[p.MAX_DIGITS:])
    return kept.encode(),sci,tail,bool(sign)

def expected(text):
    f=float(text)
    return p.bits(f) if math.isfinite(f) else None

def run(text):
    parts=input_parts(text)
    if parts is None:return
    cur=p.Cursor(*parts)
    for _ in range(3):assert not cur.advance(0,0) and cur.steps==0
    while not cur.advance(1,8):pass
    actual,stats=cur.result;want=expected(text)
    if actual!=want:raise AssertionError((text,hex(actual) if actual is not None else None,hex(want) if want is not None else None,stats))
    assert cur.max_work<=1 and cur.max_copy<=8
    return cur.steps,stats

cases=[]
for bit in [0,1,2,0xffffffffffffe,0xfffffffffffff,0x10000000000000,0x3fefffffffffffff,0x3ff0000000000000,0x433fffffffffffff,0x7feffffffffffffe,0x7fefffffffffffff]:
    m,e=p.midpoint(bit)
    for delta in [-1,0,1]:cases.append(exact_decimal(m,e,delta))
for text in ['1e-324','2.2250738585072014e-308','1.7976931348623157e308','1.7976931348623159e308','123456789012345678901234567890123456789e-200','1.'+'0'*1149+'1e-300','1.'+'0'*1152+'1e-300']:
    cases.append(text)
random.seed(123456)
for _ in range(12):
    ds=str(random.randint(1,9))+''.join(str(random.randint(0,9)) for _ in range(random.randint(0,90)))
    cases.append(ds+'e'+str(random.randint(-390,290)))
results=[]
for text in cases:
    for value in (text,'-'+text):
        result=run(value)
        if result is not None:results.append(result)
print(json.dumps({'cases':len(results),'narrowed':sum(r[1]['narrowed'] for r in results),'fallback':sum(r[1]['fallback'] for r in results),'maxSteps':max(r[0] for r in results),'maxWork':1,'maxCopyBytes':8}))
