import pathlib,difflib,sys
T=pathlib.Path(sys.argv[1]); files={}
H='🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/'
A='✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/'
def edit(rel,pairs):
    f=pathlib.Path(rel); old=f.read_text(encoding='utf-8'); new=old
    for a,b in pairs:
        assert new.count(a)==1,(rel[-40:],a[:70],new.count(a)); new=new.replace(a,b)
    f.write_text(new,encoding='utf-8'); files[rel]=(old,new)
O=H+'✍️editing/🟦️.tsx'
s=pathlib.Path(O).read_text(encoding='utf-8')
L='import { world3dSelectionActionArgs } from "../../🌐️World3dHost/🖱️interaction-domain-args/🟦️.ts";\n'
first=s.index('\nimport ')+1
edit(O,[(s[first:s.index('\n',first)+1],L+s[first:s.index('\n',first)+1]),
 ('  const active=layers.find(layer=>layer.id===selected[0]);\n','''  const chosenLayer=layers.find(layer=>layer.id===selected[0]);
  /** 🎯️ With nothing selected a painting tool aims at the topmost visible, unlocked pixel layer; nothing else does. */
  const fallbackLayer=chosenLayer===undefined&&selected.length===0&&target==="pixels"&&(isStrokeTool(tool)||isRetouchTool(tool)||tool==="gradient"||tool==="bucket"||tool==="magicEraser")?[...layers].reverse().find(layer=>layer.visible&&!layer.locked):undefined;
  const active=chosenLayer??fallbackLayer;
  /** 👁️ The layer the paint goes to is selected as the paint starts. */
  const selectPaintTarget=()=>{if(fallbackLayer)void dispatch("interactionSelect",world3dSelectionActionArgs("layers","layer",[fallbackLayer.id],"replace"));};
'''),
 ('  const filterImage=(filter:string)=>{if(!active)return;if(active.locked){setHint(text?.locked??"");return;}const layerId=active.id;','  const filterImage=(filter:string)=>{if(!chosenLayer){setHint(text?.noLayer??"");return;}if(chosenLayer.locked){setHint(text?.locked??"");return;}const layerId=chosenLayer.id;'),
 ('    const painting=tool!=="layers"&&tool!=="hand";\n','    const painting=tool!=="layers"&&tool!=="hand";\n    if(painting&&(straight||event.key===" "||event.key==="Enter"))selectPaintTarget();\n'),
 ('    setHint(active?"":text?.noLayer??"");\n    if(!ready || !active) return;\n','    setHint(active?"":text?.noLayer??"");\n    if(!ready || !active) return;\n    selectPaintTarget();\n')])
F=A+'🧬️schema/📢️fault-notices/🦀️.rs'
s=pathlib.Path(F).read_text(encoding='utf-8')
line=next(l for l in s.split('\n') if '("raster.selection.one-layer-required"' in l)
edit(F,[(line+'\n','            ("raster.selection.none", LocalizedLabel::native("No layer selected.", "Keine Ebene ausgewählt.")),\n'+line+'\n')])
R=A+'✏️editor/🧵️retained-commands/🦀️.rs'
edit(R,[('            Some([layer]) => layer.as_str(),\n            _ => return Err(Fault::from("raster.selection.one-layer-required")),','            Some([layer]) => layer.as_str(),\n            Some([]) | None => return Err(Fault::from("raster.selection.none")),\n            _ => return Err(Fault::from("raster.selection.one-layer-required")),')])
C=A+'✏️editor/📋️clipboard/✂️copy/🦀️.rs'
edit(C,[('.ok_or_else(|| invalid("raster.clipboard.one-layer-required"))?.ids;\n','.ok_or_else(|| invalid("raster.selection.none"))?.ids;\n    if ids.is_empty() { return Err(invalid("raster.selection.none")); }\n')])
(T/'paint-only-fallback-on-l2n.patch').write_text(''.join(''.join(difflib.unified_diff(o.splitlines(True),n.splitlines(True),'a/'+r,'b/'+r)) for r,(o,n) in files.items()),encoding='utf-8')
