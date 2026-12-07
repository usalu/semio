"""🎯 Checks `--tip C`: the chain tip before C is judged is B's clean file and A's new file, with bases.json hashes equal to the sha256 of the written bytes."""
import hashlib,json,os,sys
H=os.path.dirname(os.path.abspath(__file__));sha=lambda t:hashlib.sha256(t.encode()).hexdigest()
ls=["line%d"%i for i in range(1,11)];ls[8]="B";want={"d/clean/f.txt":"\n".join(ls)+"\n","d/fresh/new.txt":"A new\n"}
b=json.load(open(H+"/tip/bases.json"));ok=b=={p:sha(t) for p,t in want.items()}
for p,t in want.items():ok=ok and open(H+"/tip/"+p).read()==t
print("TIP PASS" if ok else "TIP FAIL");sys.exit(0 if ok else 1)
