"""🔒 Update only resolver entries consuming the extracted XLSX numeric kernel."""
from pathlib import Path
import tomllib

name='semio-s-artifact-stdio-xlsx-base-numeric'
consumer='semio-s-artifact-stdio-xlsx-base-commands'
locks=[p for root in (Path('✏️s'),Path('🧰️framework')) for p in root.rglob('Cargo.lock') if consumer in p.read_text(errors='ignore')]
assert len(locks)==7,locks
for path in locks:
    text=path.read_text();data=tomllib.loads(text)
    package=next(p for p in data['package'] if p['name']==consumer)
    assert name not in package.get('dependencies',[])
    marker='[[package]]\nname = "'+consumer+'"\n'
    assert text.count(marker)==1
    begin=text.index(marker);end=text.index('\n[[package]]',begin+len(marker))
    block=text[begin:end];anchor=' "semio-s-artifact-stdio-xlsx-base-mutations",\n'
    assert block.count(anchor)==1
    block=block.replace(anchor,anchor+' "'+name+'",\n')
    text=text[:begin]+block+text[end:]
    following=min(p['name'] for p in data['package'] if p['name']>name)
    marker='[[package]]\nname = "'+following+'"\n'
    assert text.count(marker)==1
    text=text.replace(marker,'[[package]]\nname = "'+name+'"\nversion = "0.1.0"\n\n'+marker)
    data=tomllib.loads(text)
    assert any(p['name']==name for p in data['package'])
    assert name in next(p for p in data['package'] if p['name']==consumer)['dependencies']
    path.write_text(text)
    print(path)
