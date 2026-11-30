"""H272: resolves the five conflict regions of chain-merge.py output (stage tree root = argv[1])."""
import sys,re
B=sys.argv[1]+"/tree/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build"
pat=re.compile(r"<<<<<<< [^\n]*\n(.*?)=======\n(.*?)>>>>>>> [^\n]*\n",re.S)
def rw(rel,fn):
    p=B+"/"+rel;s=open(p,encoding='utf8').read();s=fn(s);open(p,"w",encoding='utf8').write(s)
def gates(s):
    L=s.split("\n")
    i=[k for k,l in enumerate(L) if l.startswith("<<<<<<<")][0]
    j=[k for k,l in enumerate(L) if l.startswith(">>>>>>>")][1]
    L[i:j+1]=[L[i+2],L[j-1]]
    return "\n".join(L)
rw("🚉️land/🔬️gates/🟦️.ts",gates)
def command(s):
    m=list(pat.finditer(s));assert len(m)==2
    r1=m[0].group(2).replace("readTestFilePolicyV1,","readCheckoutTestFilePolicyV1,")
    r2=m[1].group(2).replace("tables=ports.run?.tables??readTestFileTablesV1(root);","rules=ports.run?.policy??readCheckoutTestFilePolicyV1(root),tables=ports.run?.tables??readTestFileTablesV1(root,rules);")
    r2=r2.replace("ports.run?.policy??readTestFilePolicyV1()","rules").replace("resolveTestFilesV1(root,directory,options.files)","resolveTestFilesV1(root,directory,options.files,rules)")
    r2=r2.replace("readTestFileVitestOwnersV1(root,files,ports.run?.policy??policy as TestFilePolicyV1,ports.vitest)","readTestFileVitestOwnersV1(root,files,rules,ports.vitest)")
    r2=r2.replace("routeTestFilesV1(root,files,tables,ports.run?.policy,process.platform,undefined,owners)","routeTestFilesV1(root,files,tables,rules,process.platform,undefined,owners)")
    return s[:m[0].start()]+r1+s[m[0].end():m[1].start()]+r2+s[m[1].end():]
rw("🔬️test-file/⌨️command/🟦️.ts",command)
def run(s):
    def f(m):
        o,t=m.group(1),m.group(2);return t+o.split("\n",1)[1]
    return pat.sub(f,s)
rw("🔬️test-file/🏃️run/🟦️.ts",run)
def help(s):
    def g(m):
        o=m.group(1).split("\n")[:-1];t=m.group(2).split("\n")[:-1]
        out=[];
        for l in o:
            mm=re.match(r'(\s+"  --)(json|bail|dry-run) +',l)
            out.append(mm.group(1)+mm.group(2)+" "*(12-2-len(mm.group(2)))+l[mm.end():] if mm else l)
        return "\n".join(out+[[x for x in t if "--affected" in x][0]])+"\n"
    return pat.sub(g,s)
rw("⚙️operations/🧪️tests/🧫️fixtures/📖️help/🔣️.json",help)
