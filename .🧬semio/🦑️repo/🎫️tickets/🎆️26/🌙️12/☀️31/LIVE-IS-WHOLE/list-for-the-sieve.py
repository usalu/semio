"""📥️ Turns a list of worker-readiness (written there, bytes, sum, live, path) into the sieve's input for one Mac; rows the sieve has already are skipped by the sieve itself. Reads the list, writes one file. Usage, from the checkout root: python3 -I list-for-the-sieve.py <list.tsv> <mac> <back folder> <sieved.tsv>"""
import collections,os,re,sys
N,m,B,F=sys.argv[1:5];S=os.path.expanduser('~/.local/share/semio/own-texts-secured/'+m+'/');K=collections.Counter();done={(l.split('\t')[1],l.split('\t')[5]) for l in open(F,encoding='utf8') if l.count('\t')>=6} if os.path.isfile(F) else set()
with open(B+'/'+m+'.tsv','w',encoding='utf8') as o:
    for l in open(N,encoding='utf8'):
        c=l.rstrip('\n').split('\t');w=re.match(r'(\d\d)\.(\d\d)\.(\d{4}) (\d\d:\d\d)',c[0])
        if len(c)<5 or not w:continue
        if not os.path.isfile(S+c[2]):K['no copy']+=1;continue
        x=os.path.exists(c[-1]);K['over another text' if x else 'new path']+=1;K['not sorted yet']+=(m,c[2]) not in done;o.write('\t'.join(('OVER ANOTHER TEXT' if x else 'new, may simply go','code',f'{w[1]}.{w[2]}. {w[4]}',c[-1],c[2]))+'\n')
print(m,dict(K))
