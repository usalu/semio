import json,sys
raster='✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster'
x='🏅️standards/🔖️1/🪆️subsets/✳️any'
crates=[
 ('semio-s-artifact-raster-raster-io-tests',x+'/🚪️io/🧪️tests/🥣️companion/📦️packages/🦀️rust'),
 ('semio-s-artifact-raster-raster-flatten-tests',x+'/✏️editor/🎮️commands/🥞️flatten-layers/🧵️work/🧪️tests/🥣️companion/📦️packages/🦀️rust'),
 ('semio-s-artifact-raster-raster-editor-commands-2-tests',x+'/✏️editor/🎮️commands/🪜️commands-2/🧪️tests/🥣️companion/📦️packages/🦀️rust'),
 ('semio-s-artifact-raster-raster-owned-map',x+'/🧬️schema/🗺️owned-map/📦️packages/🦀️rust'),
]
if sys.argv[1]=='workspace':
    path=raster+'/Cargo.toml'; text=open(path).read()
    head,anchor,tail=text.partition('\n]\nexclude = [')
    assert anchor
    for name,home in crates:
        if f'"{home}"' not in head: head+=f'\n    "{home}",'
        if f'[workspace.dependencies.{name}]' not in tail: tail=tail.rstrip('\n')+f'\n\n[workspace.dependencies.{name}]\npath = "{home}"\n'
    text=head+anchor+tail
    open(path,'w').write(text)
    path=raster+'/📦️packages/🦀️rust/📜️script.ts'; text=open(path).read()
    after='"semio-s-artifact-raster-raster-viewer"'
    assert text.count(after)==1
    missing=[f'"{name}"' for name,_ in crates if f'"{name}"' not in text]
    open(path,'w').write(text.replace(after,', '.join([after]+missing)))
else:
    path='📋️build-owners.json'; text=open(path).read()
    for name,home in crates:
        if f'"name": "{name}"' in text: continue
        data=json.loads(text)
        names=[owner['name'] for owner in data['owners']]
        previous=max(n for n in names if n.startswith('semio-s-artifact-raster-') and n<name)
        start=text.index(f'"name": "{previous}"')
        end=text.index('\n    }',start)+len('\n    }')
        root=f'{raster}/{home}'
        entry=json.dumps({'name':name,'root':root,'manifest':root+'/Cargo.toml','packages':[]},ensure_ascii=False,indent=2).replace('\n','\n    ')
        text=text[:end]+',\n    '+entry+text[end:]
    json.loads(text)
    open(path,'w').write(text)
