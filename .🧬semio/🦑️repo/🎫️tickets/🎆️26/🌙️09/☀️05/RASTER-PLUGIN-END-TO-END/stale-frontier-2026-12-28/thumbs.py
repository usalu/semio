import sys,os,shutil,re
L="/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/"
C=sys.argv[1]+"/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/"
def sub(p,a,b,n=1):
    s=open(C+p).read(); assert s.count(a)==n,(p[-50:],a[:90],s.count(a)); open(C+p,'w').write(s.replace(a,b))
for f in ["📚️DocumentLibrary/🖼️thumbnail/🟦️.ts","📚️DocumentLibrary/🖼️thumbnail/🌐️browser/🟦️.ts","📚️DocumentLibrary/🧪️tests/🧩️component/🖼️thumbnail/🟦️.tsx"]:
    shutil.copyfile(L+f,C+f)
S="📚️DocumentLibrary/🪝️shell/🟦️.tsx"
q=C+"📚️DocumentLibrary/🧭️session/🟦️.ts"; t=open(q).read(); open(q,'w').write(t.replace('import { createDocumentPictureTrackerV1 } from "../🖼️thumbnail/🌐️browser/🟦️.ts";\n',''))
s=open(C+S).read(); i=re.search(r"^import ",s,re.M).start(); open(C+S,'w').write(s[:i]+'import { createDocumentPictureTrackerV1 } from "../🖼️thumbnail/🌐️browser/🟦️.ts";\n'+s[i:])
sub(S,"const document: ActiveDocument = { handle, instanceId, role };","const document: ActiveDocument = { handle, app, instanceId, role };")
sub(S,"type ActiveDocument = Readonly<{ handle: PluginWasmHandle; instanceId: number;","type ActiveDocument = Readonly<{ handle: PluginWasmHandle; app: AppDefinition; instanceId: number;")
sub(S,"active = { handle, instanceId, role: \"editor\" };","active = { handle, app: primary, instanceId, role: \"editor\" };")
s=open(C+S).read()
n=s.count('const opened: ActiveDocument = { handle, instanceId, role: "editor", receipt };')
sub(S,'const opened: ActiveDocument = { handle, instanceId, role: "editor", receipt };','const opened: ActiveDocument = { handle, app, instanceId, role: "editor", receipt };',n)
live=open(L+S).read().split("\n")
def block(marker,back=0,count=1):
    i=next(k for k,l in enumerate(live) if marker in l); return "\n".join(live[i-back:i-back+count])
call=block("if (document !== null) trackDocumentPictureV1(")
view=block("captureRevision: (handle: PluginWasmHandle")
const=block("const trackDocumentPictureV1 = createDocumentPictureTrackerV1(")
k=next(k for k,l in enumerate(live) if "if (document !== null) trackDocumentPictureV1(" in l)
before=live[k-1]
sub(S,before+"\n",before+"\n"+call+"\n")
k=next(k for k,l in enumerate(live) if "captureRevision: (handle: PluginWasmHandle" in l)
sub(S,live[k-1]+"\n",live[k-1]+"\n"+view+"\n")
k=next(k for k,l in enumerate(live) if "const trackDocumentPictureV1 = createDocumentPictureTrackerV1(" in l)
sub(S,"\n".join(live[k-3:k])+"\n","\n".join(live[k-3:k])+"\n"+const+"\n")
H="📚️DocumentLibrary/🪝️shell/🟦️.tsx"
if "captureRevision?(" not in open(C+H).read():
    hl=open(L+H).read().split("\n")
    k=next(k for k,l in enumerate(hl) if "captureRevision?(handle" in l)
    sub(H,hl[k-1]+"\n",hl[k-1]+"\n"+hl[k]+"\n")
T="🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx"
if "captureRevision: async" not in open(C+T).read():
    t=open(L+T).read(); i=t.index("    captureRevision: async (handle, app, instanceId) => {"); j=t.index("    quiesce: async () => {",i)
    sub(T,"    quiesce: async () => {",t[i:j]+"    quiesce: async () => {")
P="📚️DocumentLibrary/🧪️tests/🌍️browser/🚪️page.tsx"
sub(P,"      await store.setThumbnail(id, thumbnail);","      await store.setThumbnailForHead(id, (await store.savedSnapshot(id))!.head, thumbnail);")
