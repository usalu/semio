"""usage: fixroot.py <overlay-dir>: points every `resolve(import.meta.dir, "../../..<root file>")` of an overlay test file at the live checkout root (the overlay folder is deeper than the original one)"""
import os,re,sys
ROOT="/Users/ueli/Documents/semio"
pat=re.compile(r'resolve\(\s*import\.meta\.dir\s*,\s*"(?:\.\./)+(rust-toolchain\.toml|MODULE\.bazel|package\.json)"\s*\)')
n=0
for d,_,fs in os.walk(sys.argv[1]):
    for f in fs:
        if f.endswith(".ts"):
            p=os.path.join(d,f);t=open(p,encoding="utf8").read();u=pat.sub(lambda m:'"%s/%s"'%(ROOT,m.group(1)),t)
            if u!=t:open(p,"w",encoding="utf8").write(u);n+=1
print("fixroot",n,file=sys.stderr)
