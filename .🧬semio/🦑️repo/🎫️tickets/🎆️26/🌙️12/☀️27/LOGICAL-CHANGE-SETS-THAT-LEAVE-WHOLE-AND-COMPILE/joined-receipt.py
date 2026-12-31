"""🤝️ Builds joined-receipt-stage: the receipt by which a joined serve proves its selection and its hub (g1-m03, 21 December; live has its test and its importer, not the code). Receipt, vectors and schema are m03's; plugin, dev serve, request schema and fixtures are joined by hand into live's text, without the lines of other changes (writer liveness, channel version)."""
import hashlib,json,os,re
R="/Users/ueli/Documents/semio/";O="🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/";M=os.path.expanduser("~/.local/share/semio/m03-lost-changes/m03/")+O;D=os.path.expanduser("~/.local/share/semio/joined-receipt-stage/");B={};rd=lambda p:open(p,encoding="utf8").read()
def w(p,t):q=D+"tree/"+O+p;os.makedirs(os.path.dirname(q),exist_ok=True);open(q,"w",encoding="utf8").write(t);B[O+p]=hashlib.sha256(open(R+O+p,"rb").read()).hexdigest()
def put(p,*pairs):
    t=rd(R+O+p)
    for a,b in pairs:assert t.count(a)==1,(p,t.count(a),a[:90]);t=t.replace(a,b)
    w(p,t)
def part(t,a,b,end=True):i=t.index(a);j=t.index(b,i);return t[i:j+(len(b) if end else 0)]
S="🔌️vite-plugins/🧾️serve-receipt/";m=rd(M+S+"🟦️.ts");live=rd(R+O+S+"🟦️.ts");tail=m[m.index("\nexport const OWNED_JOINED_SERVE_NONCE_ENV_V1="):];first=live[:live.index("\n")+1]
w(S+"🟦️.ts",'import {createHmac,randomBytes,timingSafeEqual} from "node:crypto";\n'+live.replace(first,first+'import joinedSchema from "./🔣️joined.json" with {type:"json"};\n',1).rstrip("\n")+"\n"+tail)
for p in(S+"🔣️joined.json",S+"🧪️tests/🔣️joined.json"):w(p,rd(M+p))
v=rd(M+"🔌️vite-plugins/🟦️.ts");l=rd(R+O+"🔌️vite-plugins/🟦️.ts");ln=lambda t,s:next(x for x in t.split("\n") if s in x)
sig=lambda t:next(x for x in t.split("\n") if 'return {name:"semio-local-hub-session",configureServer(' in x)
anchor=l.split("\n")[l.split("\n").index(ln(l,"export function semioLocalHubSessionVitePlugin")) - 1] if False else None
helper=part(v,"/** 🤝️ Reads a joined serve's selection","\n}\n");after=v[v.index(helper)+len(helper):].lstrip("\n").split("\n")[0];assert l.count(after)==1,after
prev=v.split("\n");k=next(i for i,x in enumerate(prev) if x.strip()=="const joinedNonce=process.env[OWNED_JOINED_SERVE_NONCE_ENV_V1];");nxt=prev[k+1];assert l.count(nxt)==1,nxt
imp=ln(v,"import {OWNED_JOINED_SERVE_NONCE_ENV_V1");n2=prev[prev.index(imp)-1];assert l.count(n2+"\n")==1,n2
put("🔌️vite-plugins/🟦️.ts",(n2+"\n",n2+"\n"+imp+"\n"),(after,helper+"\n"+after),(nxt,prev[k]+"\n"+nxt),(sig(l),sig(v)+"\n"+ln(v,"if(joinedNonce!==undefined)")))
E="🚀️local-hub/🏃️execution/🟦️.ts";x=rd(M+E);y=rd(R+O+E);i1=y.split("\n");firstimp=next(z for z in i1 if z.startswith("import "))
def line(t,s):r=[z for z in t.split("\n") if s in z];assert len(r)==1,(s,len(r));return r[0]
put(E,(firstimp+"\n",firstimp+'\nimport {randomBytes} from "node:crypto";\nimport {readOwnedJoinedServeReceiptV1} from "../../🔌️vite-plugins/🧾️serve-receipt/🟦️.ts";\n'),
 (line(y,"export type DevServeSpawnRequestV1 = "),line(x,"export type DevServeSpawnRequestV1 = ")),(line(y,"const env = { SEMIO_OWNED_CAD"),line(x,"const env = { SEMIO_OWNED_CAD")),
 ("  cadReceiptNonce?: string;\n","  cadReceiptNonce?: string;\n  strictJoined?: boolean;\n"),(" * shell's own language itself. */"," * shell's own language itself.\n * `strictJoined` refuses every occupied port, gives the spawned serve a one-use nonce and hands it out only once it proves that selection and hub. */"),
 (line(y,"const plan = devServePlanV1("),part(x,'  const hubUrl = options.hubUrl?.trim()',line(x,"const plan = devServePlanV1("))),(line(y,"const preparedPlan = devServePlanV1("),line(x,"const preparedPlan = devServePlanV1(")),
 (line(y,"const child = world.spawnServe("),part(x,"  const selected = { variant:",line(x,"const child = world.spawnServe("))))
q=D+"tree/"+O+E;t=rd(q);blk=part(x,"        if (joinedReceiptNonce !== undefined) {\n","\n        }\n");nx=x[x.index(blk)+len(blk):].split("\n")[0];pv=x[:x.index(blk)].rstrip("\n").split("\n")[-1];c=pv+"\n"+nx;print("after:",pv.strip()[:90],"| before:",nx.strip()[:90],t.count(c));assert t.count(c)==1;open(q,"w",encoding="utf8").write(t.replace(c,pv+"\n"+blk+nx))
Z="🧬️schema/🔣️.json";s=rd(R+O+Z);sm=rd(M+Z);two="".join(z+"\n" for z in sm.split("\n") if '"cadReceiptNonce": { "type"' in z or '"joinedReceiptNonce":' in z);nn=sm[sm.index(two)+len(two):].split("\n")[0];pp=sm[:sm.index(two)].rstrip("\n").split("\n")[-6:];ctx="\n".join(pp)+"\n"+nn;assert s.count(ctx)==1,s.count(ctx);w(Z,s.replace(ctx,"\n".join(pp)+"\n"+two+nn));json.loads(rd(D+"tree/"+O+Z))
X="🧪️tests/🧫️fixtures/🚀️local-hub.json";f=rd(R+O+X);f,n=re.subn(r'("env": \{\n)( +)("SEMIO_PLUGIN": )',lambda k:k[1]+k[2]+'"SEMIO_OWNED_CAD_SERVE_NONCE_V1": null,\n'+k[2]+'"SEMIO_OWNED_JOINED_SERVE_NONCE_V1": null,\n'+k[2]+k[3],f);want=rd(M+X).count('"SEMIO_OWNED_JOINED_SERVE_NONCE_V1": null');print("fixture places",n,"m03",want);assert n==want;json.loads(f);w(X,f)
json.dump({"version":1,"id":"joined-receipt","lane":"agent","title":"A joined serve proves its selection and its hub: the code its test and its importer already name","after":[],"bases":B,"deletes":[]},open(D+"stage.json","w"),ensure_ascii=False,indent=1);print(len(B),"files")
