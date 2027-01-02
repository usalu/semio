"""✉️ Writes, from set-aside-sharper's list, one draft per Mac (at most ten files, heaviest first): when each file was replaced, whose version came in by the store's journals, and the copy command for the person's own checkout. Leaves out what already stands in the person's folder again. Posts nothing. Usage, from the checkout root: nice python3 -I set-aside-entries.py <sharper.tsv> <out folder> [Macs to leave out …]"""
import collections,glob,json,os,re,sys,time
R=os.path.expanduser('~/.local/share/semio/set-aside-secured/');out=sys.argv[2];skip=set(sys.argv[3:]);rows=[l.rstrip('\n').split('\t') for l in open(sys.argv[1],encoding='utf8')][1:]
pick=collections.defaultdict(list);rest=collections.Counter()
for r in rows:
    if r[0] in skip or int(r[4])==0:continue
    k=r[6].split(' of ')
    if len(k)==2 and int(k[0])>=.8*int(k[1]):continue
    rest[r[0]]+=1
    if len(pick[r[0]])<10:pick[r[0]].append(r)
P={r[7] for v in pick.values() for r in v};J=collections.defaultdict(list);pat=re.compile(r'"path":\s*("(?:[^"\\]|\\.)*")')
for f in glob.glob('/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl'):
    for l in open(f,encoding='utf8',errors='replace'):
        m=pat.search(l)
        if m and json.loads(m[1]) in P:
            o=json.loads(l)
            if o.get('hlc') and o.get('path') in P:J[o['path']].append((int(o['hlc'][:13]),o.get('origin') or o['hlc'].split('-',2)[2]))
os.makedirs(out,exist_ok=True)
for m,v in pick.items():
    o=[]
    for r in v:
        rnd=open(R+m+'/'+r[2]+'.path',encoding='utf8').read().split('\n')[1].strip();t=int(rnd[:13]);b=sorted(x for x in J[r[7]] if x[0]<=t and x[1]!=m);w=b[-1] if b else None
        o.append((r,rnd,t,w))
    lines=[f"{i}. {r[7]}\n   {time.strftime('%d.%m. %H:%M',time.localtime(t/1000))}, {r[3]} lines/Zeilen, {'by/von '+w[1] if w else 'by/von ?'}\n   cp -n \".cache/f/lost/{rnd}/{os.path.basename(r[7])}\" \"{r[7]}.mine.bak\"" for i,(r,rnd,t,w) in enumerate(o,1)]
    en=f"EN: {m}: not your fault, and nothing is lost. The sync laid another version over files in your own folder that you had changed and not sent, and set yours aside. Below are the {len(o)} with the most lines that stand neither on live nor in anything you sent ({rest[m]} files in all; the rest on request). You may have dropped or rewritten some of it yourself; then there is nothing to do.\nTO GET ONE BACK: run its command in the checkout folder. It lays your text BESIDE the file, as …mine.bak, overwrites nothing, and is not sent to anybody. Compare the two, take over what you miss into the file as it is now, and send that. Please do not copy your old text over the file: the newer work of others is in there. If a command finds no file, write here; the hub has a whole copy.\nQUESTION: do you miss any of it? One line here is enough."
    de=f"DE: {m}: Das ist nicht dein Fehler, und nichts ist verloren. Der Abgleich hat in deinem eigenen Ordner Dateien, die du geändert und nicht gesendet hattest, durch eine andere Version ersetzt und deine beiseitegelegt. Unten stehen die {len(o)} mit den meisten Zeilen, die weder auf live noch in einer deiner Sendungen stehen (insgesamt {rest[m]} Dateien; die übrigen auf Wunsch). Vielleicht hast du manches selbst verworfen oder neu geschrieben; dann ist nichts zu tun.\nSO HOLST DU EINE ZURÜCK: Führe ihren Befehl im Ordner des Checkouts aus. Er legt deinen Text NEBEN die Datei, als …mine.bak, überschreibt nichts, und die Kopie wird an niemanden gesendet. Vergleiche beide, übernimm, was dir fehlt, in die Datei, wie sie jetzt ist, und sende diese. Kopiere deinen alten Text bitte nicht über die Datei: Darin steckt die neuere Arbeit anderer. Findet ein Befehl keine Datei, schreib es hier; auf dem Hub liegt eine vollständige Kopie.\nFRAGE: Fehlt dir etwas davon? Eine Zeile hier genügt."
    open(f'{out}/{m}.md','w',encoding='utf8').write(en+'\n\n'+de+'\n\nFILES / DATEIEN:\n'+'\n'.join(lines)+'\n');print(m,len(o),'of',rest[m],'| without a known other author:',sum(w is None for *_,w in o),'| whose:',dict(collections.Counter(w[1] for *_,w in o if w)))
