for tag, f in (("fem2d","C:/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎛️play-app-editor/🦀️.rs"),("fem3d","C:/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🖥️play-app/🦀️.rs")):
    s=open(f,encoding='utf-8').read()
    assert f'"{tag}.mesh.range"' not in s
    lines=s.split("\n")
    out=[]
    for line in lines:
        out.append(line)
        if line.lstrip().startswith(f'("{tag}.mesh.invalid"'):
            ind=line[:len(line)-len(line.lstrip())]
            out.append(ind+f'("{tag}.mesh.range", notice("{{value}} is not allowed for the mesh setting {{field}}: it must lie in {{range}}.", "{{value}} ist für die Netzeinstellung {{field}} nicht zulässig: Sie muss in {{range}} liegen.")),')
        if line.lstrip().startswith(f'("{tag}.analysis.invalid"'):
            ind=line[:len(line)-len(line.lstrip())]
            out.append(ind+f'("{tag}.analysis.range", notice("{{value}} is not allowed for the analysis setting {{field}}: it must lie in {{range}}.", "{{value}} ist für die Analyseeinstellung {{field}} nicht zulässig: Sie muss in {{range}} liegen.")),')
    open(f,'w',encoding='utf-8').write("\n".join(out))
    print(tag, "\n".join(out).count(f'{tag}.mesh.range'), "\n".join(out).count(f'{tag}.analysis.range'))
