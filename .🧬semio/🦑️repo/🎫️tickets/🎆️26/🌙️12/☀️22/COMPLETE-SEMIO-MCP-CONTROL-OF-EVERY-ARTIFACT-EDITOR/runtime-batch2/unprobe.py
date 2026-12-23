"""Takes the temporary probes of diag.py out of the build copy by reversing each replacement."""
C='/Users/ueli/Documents/semio/.cache/native-mcp/src/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/'
def patch(rel,old,new):
    s=open(C+rel,encoding='utf8').read()
    if s.count(new)==1: open(C+rel,'w',encoding='utf8').write(s.replace(new,old)); print('unprobed',rel.split('/')[-2])
    elif 'PROBE' in s: print('STILL PROBED',rel)
source=open(__file__.replace('unprobe.py','diag.py'),encoding='utf8').read()
start=source.index("patch('")
exec(source[start:])
