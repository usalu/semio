"""🧵️ Joins a text that was replaced from an older base back into live's present text, three ways, in a copy: the base is the one the replacing text named, or else the last text before the lost one that lies under both. Says the clashes and what would change on live; lays nothing. Usage, from the checkout root: python3 -I join-lost.py <list.tsv> <path part> <out file> [HH:MM of the loss]"""
import difflib,glob,json,os,subprocess,sys,tempfile
W='/Users/Shared/semio-store/v1/';g=lambda s:open(glob.glob(W+'blobs/'+s[:2]+'/'+s+'*')[0],encoding='utf8',newline='').read()
L=[c for c in(l.rstrip('\n').split('\t') for l in open(sys.argv[1],encoding='utf8')) if len(c)>7 and sys.argv[2] in c[7] and (len(sys.argv)<5 or sys.argv[4] in c[0])]
if len(L)!=1:sys.exit('\n'.join(f'{c[0]} {c[1]} over {c[2]} {c[7]}' for c in L) or 'not in the list')
c=L[0];base=c[4] if len(c[4])==64 else ''
if not base:
    H={}
    for f in glob.glob(W+'origins/*/segments/*.jsonl'):
        for l in open(f,encoding='utf8',errors='replace'):
            if c[5] in l:
                r=json.loads(l)
                if r.get('path')==c[7] and r.get('sha256')==c[5]:H=r
    base=H.get('base') or sys.exit('no base known')
with tempfile.TemporaryDirectory() as t:
    for n,x in(('live',open(c[7],encoding='utf8',newline='').read()),('base',g(base)),('lost',g(c[5]))):open(t+'/'+n,'w',encoding='utf8',newline='').write(x)
    r=subprocess.run(['git','merge-file','-p','--diff3',t+'/live',t+'/base',t+'/lost'],capture_output=True,text=True);a=open(t+'/live',encoding='utf8').read()
open(sys.argv[3],'w',encoding='utf8',newline='').write(r.stdout);print(c[:3],c[7],'| base',base[:8],'| clashes',r.returncode);print('\n'.join(x[:260] for x in list(difflib.unified_diff(a.split('\n'),r.stdout.split('\n'),lineterm='',n=0))[2:120]))
