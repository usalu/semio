"""🏓️ Joins `bounce-names-the-machine-stage` with group 2 into a check-only stage: its own text once it was rebased, else a three-way merge with the one known neighbouring line. Usage: python3 -I bounce-on-group-2.py <check name>"""
import hashlib,json,os,subprocess,sys
H='/Users/ueli/.local/share/semio/';R='/Users/ueli/Documents/semio/';A=H+'bounce-names-the-machine-stage/';G=H+'check-group-2c-a-stage/tree/';name=sys.argv[1];assert name.startswith('check-');O=H+name+'/';assert not os.path.exists(O),O
rd=lambda p:open(p,'rb').read();sha=lambda b:hashlib.sha256(b).hexdigest();d=json.load(open(A+'stage.json'));bases={};os.makedirs(O+'base');LINE='     if(!placement.signal.aborted)submitted=true;\n'
for p,b in d['bases'].items():
    new=rd(A+'tree/'+p);old=None if b is None else rd(G+p if os.path.exists(G+p) else R+p)
    if old is not None and sha(old)!=b:
        r=subprocess.run(['git','merge-file','-p',G+p,A+'base/'+b,A+'tree/'+p],capture_output=True);t=r.stdout.decode()
        if r.returncode:
            assert r.returncode==1 and p.endswith('checkout-test/🔌️client/🟦️.ts'),(p,r.returncode)
            head,rest=t.split('<<<<<<< ',1);mine,rest=rest.split('\n',1)[1].split('=======\n',1);theirs,tail=rest.split('>>>>>>> ',1);assert mine.startswith(LINE);t=head+LINE+theirs+tail.split('\n',1)[1]
        new=t.encode()
    bases[p]=None if old is None else sha(old)
    if old is not None:open(O+'base/'+sha(old),'wb').write(old)
    os.makedirs(os.path.dirname(O+'tree/'+p),exist_ok=True);open(O+'tree/'+p,'wb').write(new)
json.dump({"version":1,"id":name,"lane":"agent","title":"Check only, never land: bounce-names-the-machine on group 2","after":["check-group-2c-a-stage"],"bases":bases,"deletes":[]},open(O+'stage.json','w'),ensure_ascii=False,indent=2);print(name,len(bases),'files')
