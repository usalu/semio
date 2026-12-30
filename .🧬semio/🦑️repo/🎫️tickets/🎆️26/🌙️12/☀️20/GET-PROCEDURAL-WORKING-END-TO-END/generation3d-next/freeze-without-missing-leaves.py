import sys
R,A=sys.argv[1:]
def edit(f,fn):
    p=R+'/'+A+'/'+f; s=open(p).read(); t=fn(s); open(p,'w').write(t)
HEAD='        #[path = "."]\n        pub mod '
def cut(s,*names):
    for name in names:
        i=s.find(HEAD+name+' {')
        if i>=0: s=s[:i]+s[s.index(HEAD,i+len(HEAD)):]
    return s
dwg=lambda s:s.replace('/🔖️ac1024/','/🔖️ac1018/')
edit('🚪️io/📤️export/🦀️.rs',lambda s:dwg(cut(s,'png','dxf','step')))
edit('🚪️io/📥️import/🦀️.rs',lambda s:dwg(cut(s,'dxf','step')))
edit('🚪️io/🦀️.rs',lambda s:s.replace('"png" => export_leaves::png::v1_2::any::serialize_mesh_bytes(mesh),','"png" => Err(io_error("generation3d export: the PNG writer is not in this copy")),'))
def tests(s):
    s=dwg(s)
    for name in ('png','json'):
        if 'mod %s;'%name not in s: continue
        k=s.index('mod %s;'%name); i=s.rindex('#[path',0,k); s=s[:i]+s[k+len('mod %s;\n'%name):]
    return s
edit('🚪️io/🧪️tests/🔁️round-trip/🦀️.rs',tests)
