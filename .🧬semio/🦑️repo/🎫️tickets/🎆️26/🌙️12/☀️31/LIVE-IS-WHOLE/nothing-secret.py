"""🔐️ Looks through every text of a stage for what must not be shared: addresses of people, words of keys and passwords, known key forms, long random strings, network addresses, home folders, links. Prints each hit with its surroundings for a person to judge; finds nothing by itself that is written in plain words. Usage: python3 -I nothing-secret.py <stage>"""
import collections,json,os,re,sys
S=os.path.expanduser("~/.local/share/semio/"+sys.argv[1]+"/");b=json.load(open(S+"stage.json",encoding="utf8"))["bases"]
pat={"address":r"[\w.+-]+@[\w-]+\.[a-z]{2,}","words":r"(?i)\b(password|passwort|passwd|secrets?|api[_-]?keys?|bearer|authorization|cookies?|credentials?|private key|BEGIN [A-Z ]*KEY|(?:access|refresh|auth|session)[_-]?tokens?)\b","network":r"\b(?:\d{1,3}\.){3}\d{1,3}\b","home":r"/Users/(?!ueli/Documents/semio|Shared)[\w.-]+|/home/[\w.-]+","known key":r"\b(?:sk-|ghp_|gho_|github_pat_|xox[bp]-|AKIA|eyJ)[\w-]{8,}","random":r"\b[A-Za-z0-9+/_-]{32,}\b","link":r"https?://[^\s)`\"'>]+"}
H=collections.defaultdict(list)
for p in b:
    t=open(S+"tree/"+p,encoding="utf8",errors="replace").read()
    for n,r in pat.items():
        for m in re.finditer(r,t):
            s=m.group(0)
            if n=="random" and (re.fullmatch(r"[0-9a-f]{32}|[0-9a-f]{40}|[0-9a-f]{64}",s) or not(re.search(r"\d",s) and re.search(r"[A-Z]",s) and re.search(r"[a-z]",s)) or "/" in s):continue
            i=m.start();H[n].append((p.split("/")[-1],t[max(0,i-40):m.end()+40].replace("\n"," ")))
print(len(b),"files,",{n:len(H[n]) for n in pat})
for n,v in H.items():print("==",n);[print("  ",f[:44],"|",c[:180]) for f,c in v[:60]]
