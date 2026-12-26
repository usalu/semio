# Clones the live tree (APFS clone, no links, no .git/.cache/node_modules/target/tickets) into .cache/native-mcp/turnout-src for cargo carried.
import ctypes,os
root='/Users/ueli/Documents/semio'; out=root+'/.cache/native-mcp/turnout-src'
clonefile=ctypes.CDLL(None,use_errno=True).clonefile
skip={'.git','.cache','node_modules','target','🎫️tickets'}
done=left=0
for here,dirs,files in os.walk(root):
    dirs[:]=[d for d in dirs if d not in skip and not os.path.islink(os.path.join(here,d))]
    into=out+here[len(root):]; os.makedirs(into,exist_ok=True)
    for name in files:
        source=os.path.join(here,name); target=os.path.join(into,name)
        if os.path.islink(source) or not os.path.isfile(source): left+=1; continue
        if os.path.exists(target): continue
        if clonefile(os.fsencode(source),os.fsencode(target),0): raise OSError(ctypes.get_errno(),source)
        done+=1
print(done,'files cloned,',left,'links left out')
