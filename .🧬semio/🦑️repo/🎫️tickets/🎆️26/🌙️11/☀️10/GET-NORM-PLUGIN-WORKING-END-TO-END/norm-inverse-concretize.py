import glob,re,sys
def match(s,i,open_c,close_c):
    d=0;j=i;q=None
    while j<len(s):
        c=s[j]
        if q:
            if c=='\\':j+=2;continue
            if c==q:q=None
        elif c=='"':q='"'
        elif c==open_c:d+=1
        elif c==close_c:
            d-=1
            if d==0:return j
        j+=1
    raise ValueError('unbalanced')
SIG=re.compile(r'pub fn inverse<Op>\((_?payload): &(\w+), (_?base): &(\w+)\) -> Result<Vec<Op>, semio_framework_value::ValueError> where Op: From<([\w:]+)> \{')
def inverse_file(t):
    m=SIG.search(t)
    if not m:raise ValueError('signature')
    start=m.end()-1;end=match(t,start,'{','}')
    body=t[start+1:end]
    body=body.replace('return Ok(Vec::new())','return None')
    while True:
        i=body.find('vec![Op::from(')
        if i<0:break
        p=i+len('vec![Op::from')
        q=match(body,p,'(',')')
        if body[q+1]!=']':raise ValueError('vec')
        body=body[:i]+'Some('+body[p+1:q]+')'+body[q+2:]
    body=body.replace('Vec::new()','None')
    i=body.find('Ok(')
    if i<0:raise ValueError('Ok')
    q=match(body,i+2,'(',')')
    body=body[:i]+body[i+3:q]+body[q+1:]
    if re.search(r'\bOp\b|vec!|Ok\(|Err\(',body):raise ValueError('residual')
    head=f'pub fn inverse({m.group(1)}: &{m.group(2)}, {m.group(3)}: &{m.group(4)}) -> Option<{m.group(5)}> {{'
    return t[:m.start()]+head+body+t[end:]
LEAF=re.compile(r'fn inverse\(&self, base: &(\w+)\) -> Result<Vec<Op>, semio_framework_value::ValueError> \{')
def leaf_file(t):
    m=LEAF.search(t)
    if not m:raise ValueError('leaf')
    start=m.end()-1;end=match(t,start,'{','}')
    body=t[start+1:end]
    c=re.search(r'crate::\w+::inverse::inverse\(self, base\)',body)
    if not c:raise ValueError('call')
    new=f'\n        Ok(match {c.group(0)} {{\n            Some(inverse) => vec![Op::from(inverse)],\n            None => Vec::new(),\n        }})\n    '
    return t[:start+1]+new+t[end:]
def run(root,apply):
    n=0;bad=[]
    for f in glob.glob(root+'/**/↩️inverse/🦀️.rs',recursive=True):
        leaf=f.replace('/↩️inverse/🦀️.rs','/🦀️.rs')
        try:
            a=inverse_file(open(f,encoding='utf8').read());b=leaf_file(open(leaf,encoding='utf8').read())
        except Exception as e:bad.append((f,str(e)));continue
        if apply:
            open(f,'w',encoding='utf8').write(a);open(leaf,'w',encoding='utf8').write(b)
        n+=1
    return n,bad
if __name__=='__main__':
    n,bad=run(sys.argv[1],sys.argv[2]=='apply')
    print(n,'ok',len(bad),'bad')
    for b in bad[:20]:print(b)
