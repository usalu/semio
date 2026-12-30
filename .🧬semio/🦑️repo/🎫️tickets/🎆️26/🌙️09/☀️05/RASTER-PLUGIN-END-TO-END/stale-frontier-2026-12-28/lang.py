import re,os,sys
R=sys.argv[1]+"/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/"
two=re.compile(r'(?:[Ll]ocale\w*(?:\.current)?|language)(?:\.toLowerCase\(\))?(?:\s*===\s*["\']de["\']|\.startsWith\(["\']de["\']\))')
one=re.compile(r'\?\?\s*["\']en["\']|\?\s*["\']de["\']\s*:\s*["\']en["\']|:\s*["\']en["\']\s*;|:\s*string\s*=\s*["\']en["\']|locale:\s*["\']en["\']\s*\}|NumberFormat\(["\']en["\']')
skip={"node_modules","📖️stories","🧪️tests","target","🌐️World3dHost"}
def sources(d):
    for b,sub,files in os.walk(d):
        sub[:]=[s for s in sub if s not in skip]
        for f in files:
            if re.search(r'\.tsx?$',f) and not re.search(r'\.(test|story)\.',f): yield os.path.join(b,f)
roots=["🧱️elements","🎯️targets/⚛️react","🎯️targets/🧊️wgpu/🌐️browser-host","🎯️targets/🧊️wgpu/🚚️browser-frame-transport"]
seen=set()
for i,r in enumerate(roots):
    for p in sources(R+r):
        L=open(p).read().split("\n")
        for n,l in enumerate(L):
            a=one.search(l)
            b= r=="🧱️elements" and two.search(l) and not re.search(r'\?\s*"de"\s*:\s*"en"',l) and not re.search(r'[=!]==\s*["\']en["\']',"\n".join(L[max(0,n-6):n+2]))
            if a or b:
                print(("ONE " if a else "TWO ")+p[len(R):].replace("🧱️elements/","")+f":{n+1}: "+l.strip()[:230])
