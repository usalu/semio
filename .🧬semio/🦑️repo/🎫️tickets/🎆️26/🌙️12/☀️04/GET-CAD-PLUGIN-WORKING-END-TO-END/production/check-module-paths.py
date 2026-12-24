"""🧭️ Proves that every Rust `#[path]` module and `include_str!`/`include_bytes!` file below the given roots exists. Usage: python3 check-module-paths.py [root…] (default: the CAD plugin). Exit 1 lists the absent files."""
import os,re,sys

repository=os.path.dirname(os.path.abspath(__file__))
while not os.path.exists(os.path.join(repository,"Cargo.toml")): repository=os.path.dirname(repository)
roots=sys.argv[1:] or ["✏️s/🔌️plugins/📐️cad"]
token=re.compile(r'//[^\n]*|/\*.*?\*/|r(#*)".*?"\1|include_(?:str|bytes)!\s*\(\s*"([^"]+)"|#\[path\s*=\s*"([^"]+)"\]|\'(?:\\.[^\']*|[^\'\\\n])\'|"(?:[^"\\]|\\.)*"|\bmod\s+(\w+)\s*([;{])|[{}]',re.S)
absent,checked=set(),0

def scan(source):
    global checked
    text=open(source,encoding="utf8").read();folder=os.path.dirname(source);stack=[];pending=None
    for match in token.finditer(text):
        part=match[0]
        if match[2] or match[3]:
            if match[3]: pending=match[3]
            else: expect(os.path.join(folder,match[2]),source)
        elif match[4]:
            base=os.path.join(folder,*[name for name in stack if name is not None])
            if match[5]=="{": stack.append(pending or match[4])
            elif pending: expect(os.path.join(base,pending),source)
            pending=None
        elif part=="{": stack.append(None)
        elif part=="}" and stack: stack.pop()

def expect(path,source):
    global checked
    checked+=1
    path=os.path.normpath(re.sub(r"\\u\{([0-9a-fA-F]+)\}",lambda code:chr(int(code[1],16)),path))
    if not os.path.isfile(path): absent.add((os.path.relpath(path,repository),os.path.relpath(source,repository)))

for root in roots:
    for folder,folders,files in os.walk(os.path.join(repository,root)):
        folders[:]=[name for name in folders if name not in("node_modules","target","🗑️generated",".git")]
        for name in files:
            if name.endswith(".rs"): scan(os.path.join(folder,name))
for path,source in sorted(absent): print(f"ABSENT {path}\n  declared in {source}")
print(f"{checked} declared files checked, {len(absent)} absent")
sys.exit(1 if absent else 0)
