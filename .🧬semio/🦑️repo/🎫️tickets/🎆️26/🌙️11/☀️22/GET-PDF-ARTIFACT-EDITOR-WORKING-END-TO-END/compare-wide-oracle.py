"""🆚 Independently verify a 105-page comparison fixture."""
import difflib,hashlib,json,pathlib,sys
import pymupdf,pypdf
TOTAL=105
def verify(path,kind):
    with pymupdf.open(path) as mu:
        py=pypdf.PdfReader(path,strict=True); assert len(mu)==len(py.pages)==TOTAL
        result=[]
        for i in range(TOTAL):
            marker=('OLD' if kind=='before' else 'NEW')+f'{i+1:03d}'
            expected=f'PAGE{i+1:03d} shared stable {marker} tail'
            for text in (mu[i].get_text(),py.pages[i].extract_text()): assert text.strip()==expected,(i,text)
            result.append(expected.split())
    return result

def fixture(folder):
    folder.mkdir(parents=True,exist_ok=True)
    for kind in ('before','after'):
        d=pymupdf.open()
        for i in range(TOTAL):
            page=d.new_page(width=400,height=200);marker=('OLD' if kind=='before' else 'NEW')+f'{i+1:03d}'
            page.insert_text((30,70),f'PAGE{i+1:03d} shared stable {marker} tail')
        d.save(folder/(kind+'.pdf'),deflate=True);d.close()
    return check(folder)
def check(folder):
    a,b=verify(folder/'before.pdf','before'),verify(folder/'after.pdf','after')
    changes=[]
    for i,(left,right) in enumerate(zip(a,b),1):
        ops=[x for x in difflib.SequenceMatcher(a=left,b=right,autojunk=False).get_opcodes() if x[0]!='equal']
        assert len(ops)==1 and ops[0][0]=='replace' and left[ops[0][1]:ops[0][2]]==[f'OLD{i:03d}'] and right[ops[0][3]:ops[0][4]]==[f'NEW{i:03d}']
        changes.append(i)
    return {'pages':TOTAL,'changes':len(changes),'listed':100,'omitted':5,'first':['OLD001','NEW001'],'last':['OLD100','NEW100'],'readers':['pymupdf','pypdf'],'beforeSha256':hashlib.sha256((folder/'before.pdf').read_bytes()).hexdigest(),'afterSha256':hashlib.sha256((folder/'after.pdf').read_bytes()).hexdigest()}
if __name__=='__main__':
    folder=pathlib.Path(sys.argv[2]); print(json.dumps(fixture(folder) if sys.argv[1]=='fixture' else check(folder)))
