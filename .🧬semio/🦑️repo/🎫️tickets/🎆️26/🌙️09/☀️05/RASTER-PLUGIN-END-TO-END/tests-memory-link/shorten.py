"""Rewrites Mach-O objects and rlibs so every long symbol name becomes a short digest: a stand-in for hashed mangling on an existing link."""
import sys,struct,hashlib,os,subprocess

def obj(m):
    if m[:4]!=b'\xcf\xfa\xed\xfe': return m
    ncmds=struct.unpack_from('<I',m,16)[0]; o=32
    for _ in range(ncmds):
        cmd,sz=struct.unpack_from('<II',m,o)
        if cmd==2: break
        o+=sz
    else: return m
    symoff,nsyms,stroff,strsize=struct.unpack_from('<IIII',m,o+8)
    assert stroff+strsize+8>=len(m), ('strtab not last',stroff,strsize,len(m))
    b=bytearray(m[:stroff]); tab=m[stroff:stroff+strsize]; new=bytearray(b'\0'); seen={}
    for i in range(nsyms):
        at=symoff+16*i; x=struct.unpack_from('<I',b,at)[0]
        if x==0: continue
        name=tab[x:tab.index(b'\0',x)]
        if x not in seen:
            if len(name)>80 and name.startswith((b'__R',b'___R',b'GCC_except')): name=b'__RH'+hashlib.sha1(name).hexdigest().encode()
            elif len(name)>80 and b'__R' in name: name=name[:name.index(b'__R')]+b'__RH'+hashlib.sha1(name).hexdigest().encode()
            seen[x]=len(new); new+=name+b'\0'
        struct.pack_into('<I',b,at,seen[x])
    new+=b'\0'*(-len(new)%8)
    struct.pack_into('<I',b,o+20,len(new))
    return bytes(b)+bytes(new)

def members(d):
    off=8
    while off+60<=len(d):
        h=d[off:off+60]; size=int(h[48:58]); name=h[:16].rstrip(); start=off+60; n=size
        if name.startswith(b'#1/'):
            l=int(name[3:]); name=d[start:start+l].rstrip(b'\0'); start+=l; n-=l
        yield name,d[start:start+n]
        off+=60+size+(size&1)

def write(src,dst):
    d=open(src,'rb').read()
    if not d.startswith(b'!<arch>\n'):
        open(dst,'wb').write(obj(d)); return
    out=bytearray(b'!<arch>\n')
    for name,body in members(d):
        if name.startswith(b'__.SYMDEF') or name.endswith(b'.rmeta'): continue
        body=obj(body); pad=name+b'\0'*(8-(len(name)+60+len(out))%8)
        body+=b'\n'*(-len(body)%8)
        total=len(pad)+len(body)
        out+=f'{"#1/%d"%len(pad):<16}{0:<12}{0:<6}{0:<6}{644:<8}{total:<10}`\n'.encode()+pad+body
    open(dst,'wb').write(out)
    subprocess.run(['ranlib',dst],check=True,stderr=subprocess.DEVNULL)
