X='✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor'
def rd(p): return open(p,encoding='utf-8').read()
def sub(p,old,new):
    s=rd(p); assert s.count(old)==1,(p,old[:60],s.count(old)); open(p,'w',encoding='utf-8').write(s.replace(old,new))
a=X+'/🔁️action-bridge/🦀️.rs'
if '"setViewAid"' not in rd(a):
    sub(a,'        "transformImage" => ','''        "setViewAid" => RasterCommand::SetViewAid(decode(action, patch_args(args, &[]))?),
        "addGuide" => RasterCommand::AddGuide(decode(action, number_input(action, args)?)?),
        "moveGuide" => RasterCommand::MoveGuide(decode(action, number_input(action, args)?)?),
        "removeGuide" => RasterCommand::RemoveGuide(decode(action, plain())?),
        "clearGuides" => RasterCommand::ClearGuides(decode(action, plain())?),
        "transformImage" => ''')
print([l.strip()[:80] for l in rd(a).split('\n') if 'fn patch_args' in l or 'fn number_input' in l or 'setLayerClipping' in l or 'patchLayer' in l])
t=X+'/🗣️terminology/🦀️.rs'
if 'view_aids:' not in rd(t):
    rows=''
    for k,en,de in [('view_aids','View','Ansicht'),('rulers','Rulers','Lineale'),('grid','Grid','Raster'),('grid_spacing','Grid spacing','Rasterabstand'),('show_guides','Guides','Hilfslinien'),('snapping','Snapping','Einrasten'),('add_horizontal_guide','Add horizontal guide at','Horizontale Hilfslinie anlegen bei'),('add_vertical_guide','Add vertical guide at','Vertikale Hilfslinie anlegen bei'),('horizontal_guide','Horizontal guide','Horizontale Hilfslinie'),('vertical_guide','Vertical guide','Vertikale Hilfslinie'),('remove_guide','Remove guide','Hilfslinie entfernen'),('clear_guides','Clear guides','Hilfslinien löschen')]:
        rows+=f'        {k}: native_en "{en}", native_de "{de}", reuse_en "{en}", reuse_de "{de}";\n'
    line=[l for l in rd(t).split('\n') if 'selection_border:' in l][0]
    sub(t,line+'\n',line+'\n'+rows)
p=X+'/📌️panels/🔍️inspection/🦀️.rs'
if 'mod view_aids' not in rd(p):
    sub(p,'mod operations;','mod operations;\n#[path = "🧭️view-aids/🦀️.rs"]\nmod view_aids;')
s=rd(p)
print([ (i,l.strip()[:150]) for i,l in enumerate(s.split('\n')) if 'tree.build()' in l or 'fn render' in l or 'mod operations' in l or '.section(' in l])
