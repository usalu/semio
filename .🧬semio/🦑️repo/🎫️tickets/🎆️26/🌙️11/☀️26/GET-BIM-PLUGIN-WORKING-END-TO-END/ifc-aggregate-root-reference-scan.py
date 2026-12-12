import os,re,sys
from pathlib import Path
root=Path(sys.argv[1]).resolve(); target=(root/'✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🦀️.rs').resolve()
skip={'target','node_modules','dist','.git','.cache','🗑️generated'}
refs=[]; total=0
for folder in sys.argv[2:] or ('✏️s/🔌️plugins/🗄️stdio',):
    for directory,dirs,files in os.walk(root/folder):
        dirs[:]=[d for d in dirs if d not in skip]
        for name in files:
            if not name.endswith(('.rs','.ts','.tsx','.toml','.json','.mjs','.js','.py')): continue
            file=Path(directory)/name
            try:
                with file.open(encoding='utf-8') as stream:
                    for number,line in enumerate(stream,1):
                        if '🦀️.rs' not in line: continue
                        for match in re.finditer(r'''["']([^"'\n]*🦀️\.rs)["']''',line):
                            ref=match.group(1)
                            if (file.parent/ref).resolve()==target or '🏗️ifc/🦀️.rs' in ref:
                                refs.append((str(file.relative_to(root)),number,ref))
                total+=1
            except (UnicodeError,OSError):
                pass
print('files scanned',total)
for row in refs: print(*row,sep=':')
