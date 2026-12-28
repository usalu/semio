S=A+"🧬️schema/"
MJ=S+"🧬️mutations/🔣️.json"
U="https://json.schemas.assets.semio-tech.com/s/draw/drawing/1/"
last='    {\n      "$ref": "'+U+'style/mutation/replace-text-path/schema.json"\n    },\n'
ids=[]
for path in ["🧱️structure/🧬️schema/🧬️mutations/📥️import-font-asset","🧱️structure/🧬️schema/🧬️mutations/🗑️remove-font-asset","🎨️style/🧬️schema/🧬️mutations/🔤️replace-text-font"]:
    ids.append(json.loads(text(P+path+"/🧬️schema/🔣️.json"))["$id"])
sub(MJ,last,last+"".join('    {\n      "$ref": "'+i+'"\n    },\n' for i in ids))
G=S+"🧬️mutations/🔗️.graphql"
sub(G,"type ReplaceTextPath {\n  layerId: String!\n  path: DrawingTextPath\n}\n","type ReplaceTextPath {\n  layerId: String!\n  path: DrawingTextPath\n}\n\n# 🔤️ Mirrors Rust `ReplaceTextFont`, `ImportFontAsset` and `RemoveFontAsset`; the font types are declared by the artifact schema.\ntype ReplaceTextFont {\n  layerId: String!\n  font: DrawingTextFont\n}\n\ntype ImportFontAsset {\n  assetId: String!\n  asset: DrawingFontAsset!\n}\n\ntype RemoveFontAsset {\n  assetId: String!\n}\n")
sub(G,"  | ReplaceTextPath\n","  | ReplaceTextPath\n  | ReplaceTextFont\n  | ImportFontAsset\n  | RemoveFontAsset\n")
T_=A+"🚪️io/📝️text/🧬️mutations/"
g4=T_+"🅰️.g4"
sub(g4,"| replaceTextPath |","| replaceTextPath | replaceTextFont |")
sub(g4,"replaceTextPath: 'replace-text-path' SP id SP textPathBlock? ;\n","replaceTextPath: 'replace-text-path' SP id SP textPathBlock? ;\nreplaceTextFont: 'replace-text-font' SP id SP textFontBlock? ;\ntextFontBlock: 'font' '{' 'family=' text SP 'weight=' number '}' ;\n")
gr=T_+"📖️.grammar.semio"
sub(gr,"/ replace-text-path\n","/ replace-text-path / replace-text-font\n")
sub(gr,'replace-text-path = "replace-text-path" SP id SP text-path-block?\n','replace-text-path = "replace-text-path" SP id SP text-path-block?\nreplace-text-font = "replace-text-font" SP id SP text-font-block?\ntext-font-block = "font" "{" "family=" text SP "weight=" number "}"\n')
eb=T_+"🔤️.ebnf"
sub(eb,"replace text path = 'replace-text-path', space, id, space, [ text path block ] ;\n","replace text path = 'replace-text-path', space, id, space, [ text path block ] ;\nreplace text font = 'replace-text-font', space, id, space, [ text font block ] ;\ntext font block = 'font', '{', 'family=', text, space, 'weight=', number, '}' ;\n")
s=cur(eb); m=re.search(r"[^\n]*replace text path[^\n]*\|[^\n]*|\| replace text path",s)
if m: sub(eb,m.group(0),m.group(0).replace("replace text path","replace text path | replace text font",1),times=s.count(m.group(0)))
PL=A+"✏️editor/🎮️commands/🩹️patch-layer/🟦️.ts"
sub(PL,'  case "replaceTextPath":return layer.kind==="text"&&!equivalent(layer.path,mutation.path);\n','  case "replaceTextPath":return layer.kind==="text"&&!equivalent(layer.path,mutation.path);\n  case "replaceTextFont":return layer.kind==="text"&&!equivalent(layer.font,mutation.font);\n')
