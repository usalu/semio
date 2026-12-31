"""Replaces the generator contract of the mutation source authority in a taxonomy text, keeping every other byte."""
import sys,json
def edit(text):
    D="🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/"
    a=text.index('\n    "mutation-source-authority": {');b=text.index('\n    "playground-session": {',a)
    seg=text[a:b]
    def sub(o,n):
        nonlocal seg
        assert seg.count(o)==1,(o,seg.count(o));seg=seg.replace(o,n)
    sub('"%s📦️packages/🦀️rust/📜️script.ts",\n'%D,'"%s📦️packages/🦀️rust/📜️script.ts",\n        "%s🗂️mutation-authority-index/🟦️.ts",\n        "✏️s/**/🧬️mutations/**/*.rs",\n        "🧰️framework/**/🧬️mutations/**/*.rs",\n'%(D,D))
    sub('"path": "%s🔣️mutation-authority.json",'%D,'"path": "%s🗂️mutation-authority",'%D)
    a2=seg.index('"reason": "');b2=seg.index('"\n',a2+11)
    seg=seg[:a2]+'"reason": "The mutation derive macros read and track only the common file and the shard of their own mutation root in this directory, both projected from the taxonomy (one shard per mutation collection with Rust source), so a taxonomy entry for one root never recompiles a crate that derives below another'+seg[b2:]
    out=text[:a]+seg+text[b:];json.loads(out);return out
if __name__=="__main__":
    p=sys.argv[1];t=open(p,encoding="utf8").read();open(p,"w",encoding="utf8").write(edit(t))
