import re
D="stage/tree/✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/"
def ed(f,fn):
    s=open(D+f,encoding="utf-8").read(); n=fn(s); assert n!=s,f; assert "CatalogIndex" not in n and "index:" not in n.replace("zindex",""),(f,[l for l in n.split("\n") if "ndex" in l][:3]); open(D+f,"w",encoding="utf-8").write(n)
def ts(s):
    s=s.replace("  /** @state artifact */\n  index: CatalogIndex;\n","")
    s=re.sub(r"export interface CatalogIndexEntry \{.*?\n\}\n\nexport interface CatalogIndex \{.*?\n\}\n\n","",s,flags=re.S)
    s=s.replace(" index: normWireRequired(normWireRef(() => parseCatalogIndex)),","")
    s=re.sub(r"export const parseCatalogIndexEntry:[^\n]*\nexport const parseCatalogIndex:[^\n]*\n","",s)
    return s
def gq(s):
    s=re.sub(r"type CatalogIndexEntry \{[^\n]*\ntype CatalogIndex \{[^\n]*\n","",s)
    return s.replace("  index: CatalogIndex! @state(class: ARTIFACT)\n","")
def pr(s):
    s=re.sub(r"message CatalogIndexEntry \{[^\n]*\nmessage CatalogIndex \{[^\n]*\n","",s)
    return s.replace("  // @state artifact\n  CatalogIndex index = 6;\n","")
for pre in ["📸️snapshot/",""]:
    ed(pre+"🟦️.ts",ts); ed(pre+"🔗️.graphql",gq); ed(pre+"🛰️.proto",pr)
