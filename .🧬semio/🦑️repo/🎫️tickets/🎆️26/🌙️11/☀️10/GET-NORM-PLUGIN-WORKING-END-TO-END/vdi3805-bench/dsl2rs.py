import re,sys,os
A,out=sys.argv[1:3]
T=re.compile(r'\s*(?:"((?:[^"\\]|\\.)*)"|([\[\]{}=])|([^\s\[\]{}="]+))')
def camel(k): return re.sub(r'-(\w)',lambda m:m.group(1).upper(),k)
def cc(k): return k if re.match(r'(geom|curve)-',k) else camel(k)
def scal(tok):
    q,v=tok
    if q: return 'S(%s)'%rs(v)
    if v=='null': return 'Z'
    if v in('true','false'): return 'B(%s)'%v
    if re.fullmatch(r'\d+',v): return 'U(%s)'%v
    if re.fullmatch(r'-?\d+(\.\d+)?(e-?\d+)?',v): return 'F(%r)'%float(v)
    return 'S(%s)'%rs(v)
def rs(v): return '"'+v.replace('\\','\\\\').replace('"','\\"')+'"'
STR={'id','text','locale','family','symbol','kind','medium','headerVersion','systemCode','subsystem','created','manufacturer','charset','articleNumber','productGroup','manufacturerCode','fields','functionRefs','geometryRef','accessoryId','componentId'}
REC={'catalog':['file','extensions','products'],'file':['header-version','manufacturer','created','charset','record-count','building-system-number','extensions'],'building-system-number':['system-code','subsystem','sequence'],'extensions':['fields'],'bbox':['min-x','min-y','min-z','max-x','max-y','max-z'],'x-unit':['symbol','kind','delta','si-factor'],'y-unit':['symbol','kind','delta','si-factor'],'correction-as-of':['year','month'],'limits':['max-file-bytes','max-records','max-field-length','max-nesting-depth']}
class R:
    def __init__(s,t):
        s.t=[]
        i=0
        while i<len(t):
            m=T.match(t,i)
            if not m: break
            i=m.end(); s.t.append((True,m.group(1)) if m.group(1) is not None else (False,m.group(2) or m.group(3)))
        s.i=0
    def pk(s,o=0): return s.t[s.i+o] if s.i+o<len(s.t) else (False,None)
    def nx(s): s.i+=1; return s.t[s.i-1]
    def ex(s,c): t=s.nx(); assert t==(False,c),(t,c,s.t[s.i-8:s.i+6])
    def iskey(s): return not s.pk()[0] and s.pk()[1] not in(None,'{','}','[',']','=') and (s.pk(1)==(False,'=') or s.pk()[1] in('products','connections','points') and s.pk(1)==(False,'['))
    def text(s,k):
        t=s.nx(); return 'Z' if t==(False,'null') else ('S(%s)'%rs(t[1]) if k in STR else scal(t))
    def rec(s,names=None):
        o=[]
        while s.iskey() and (names is None or s.pk()[1] in names) and (cc(s.pk()[1]) not in [k for k,_ in o]):
            k=s.nx()[1]
            o.append((cc(k),s.table(k) if s.pk()!=(False,'=') else (s.ex('='),s.val(k))[1]))
        if o and o[0][0]=='id' and any(k=='attributes' for k,_ in o) and not any(k=='geometryRef' for k,_ in o): o.append(('geometryRef','Z'))
        return o
    def val(s,k):
        if s.pk()==(False,'{'):
            s.nx(); r=s.rec(); s.ex('}'); return obj(r)
        if s.pk()==(False,'['):
            s.nx(); a=[]
            while s.pk()!=(False,']'): a.append(s.val(k))
            s.nx(); return 'A(vec![%s])'%','.join(a)
        if k in REC and s.iskey(): return obj(s.rec(REC[k]))
        return s.text(camel(k))
    def table(s,k):
        s.ex('['); cols=[]
        while s.pk()!=(False,']'): cols.append(s.nx()[1].split(':'))
        s.nx(); s.ex('{'); rows=[]
        while s.pk()!=(False,'}'):
            r=[]
            for n,ty in cols:
                if ty=='TUPLE': r.append((camel(n),'A(vec![%s])'%','.join('F(%r)'%float(x) for x in s.nx()[1].split(','))))
                elif ty=='QTY': r.append((camel(n),'F(%r)'%float(s.nx()[1].replace('mm',''))))
                elif ty=='NUM': r.append((camel(n),'F(%r)'%float(s.nx()[1])))
                elif ty in('TEXT','UINT'): r.append((camel(n),s.text(camel(n))))
                else: r.append((camel(n),s.val(n)))
            rows.append(obj(r))
        s.nx(); return 'A(vec![%s])'%','.join(rows)
def obj(r): return 'O(vec![%s])'%','.join('(%s,%s)'%(rs(k),v) for k,v in r)
L=['use semio_framework_value::*;use DslValue::{Array as A,Null as Z,Bool as B};fn S(s:&str)->DslValue{DslValue::String(s.into())}fn U(v:u64)->DslValue{DslValue::uint(v)}fn F(v:f64)->DslValue{DslValue::float(v)}fn O(v:Vec<(&str,DslValue)>)->DslValue{DslValue::Object(v.into_iter().map(|(k,v)|(k.to_string(),v)).collect())}pub fn assets()->Vec<(&\'static str,DslValue)>{vec![']
for d in sorted(os.listdir(A)):
    f=[x for x in os.listdir(os.path.join(A,d)) if x.endswith('dsl.semio')][0]
    r=R(open(os.path.join(A,d,f),encoding='utf-8').read().split('\n',1)[1])
    v=obj(r.rec()); assert r.i==len(r.t),(d,r.t[r.i:r.i+5]); L.append('(%s,%s),'%(rs(re.sub(r'^[^a-z]+','',d)),v))
L.append(']}'); open(out,'w',encoding='utf-8').write('\n'.join(L))
