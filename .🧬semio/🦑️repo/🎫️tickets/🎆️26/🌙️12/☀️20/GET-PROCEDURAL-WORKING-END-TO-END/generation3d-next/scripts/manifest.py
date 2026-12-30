import sys
# args: pairs "<package> <folder under 3d/📐️brep> <existing sibling package>"
F='/Users/ueli/Documents/semio/🧰️framework/Cargo.toml'
TS='/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🧊️3d/🧪️tests/🔬️rust-package-commands/🟦️.ts'
for arg in sys.argv[1:]:
    name,folder=arg.split('=')
    path='🔨️modules/🧊️3d/📐️brep/'+folder+'/📦️packages/🦀️rust'
    t=open(F).read()
    if name+']' not in t:
        anchor='    "🔨️modules/🧊️3d/📐️brep/🛠️operations/🔀️boolean/🧵️stitch/📦️packages/🦀️rust",\n'
        assert t.count(anchor)==1
        t=t.replace(anchor,anchor+'    "%s",\n'%path)
        k='[workspace.dependencies.semio-framework-3d-brep-boolean-stitch]'
        j=t.index(k); ls=t.rfind('\n',0,j)+1; pad=t[ls:j]
        t=t[:ls]+pad+'[workspace.dependencies.%s]\n'%name+pad+'path = "%s"\n\n'%path+t[ls:]
        open(F,'w').write(t)
    print('  member:  "%s",\n  [workspace.dependencies.%s]\n  path = "%s"'%(path,name,path))
import glob
G=glob.glob('/Users/ueli/Documents/semio/.🧬semio/*repo/*tickets/*26/*12/*20/GET-PROCEDURAL-WORKING-END-TO-END/framework-crates.txt')[0]
for arg in sys.argv[1:]:
    name,folder=arg.split('=')
    if name+' ' not in open(G).read():
        open(G,'a').write('%s 🔨️modules/🧊️3d/📐️brep/%s/📦️packages/🦀️rust\n'%(name,folder))
