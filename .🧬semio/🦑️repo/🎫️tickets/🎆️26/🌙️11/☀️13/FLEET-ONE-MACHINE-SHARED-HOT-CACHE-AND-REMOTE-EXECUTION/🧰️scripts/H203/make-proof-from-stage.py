"""H194: copies one staged test file into the proof folder with every relative import rewritten to the absolute live path it would have at its staged location. usage: make-proof-from-stage.py <staged file relative to tree> <proof out>"""
import os,re,sys
ROOT="/Users/ueli/Documents/semio"
SP="/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H203/s2/tree"
rel,out=sys.argv[1:3]
text=open(os.path.join(SP,rel),encoding="utf8").read();base=os.path.dirname(os.path.join(ROOT,rel))
spec=re.compile(r'''((?:from|import)\s*\(?\s*["'])(\.{1,2}/[^"']+)(["'])''')
def sub(m):
    return m.group(1)+os.path.normpath(os.path.join(base,m.group(2)))+m.group(3)
os.makedirs(os.path.dirname(out),exist_ok=True);open(out,"w",encoding="utf8").write(spec.sub(sub,text))
