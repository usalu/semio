"""Prints the chain of biggest members of one type from a -Zprint-type-sizes log: type-tree.py <log> <type name prefix> [depth]."""
import re,sys
blocks={};cur=None
for line in open(sys.argv[1],encoding='utf8',errors='replace'):
    m=re.match(r'print-type-size type: `(.*)`: (\d+) bytes',line)
    if m: cur=m.group(1); blocks[cur]=(int(m.group(2)),[]); continue
    if cur: blocks[cur][1].append(line[len('print-type-size '):].strip())
seen=set()
def show(name,depth):
    if name not in blocks or name in seen or depth>int(sys.argv[3] if len(sys.argv)>3 else 6): return
    seen.add(name); size,lines=blocks[name]
    rows=[]
    for l in lines:
        m=re.match(r'(?:field|local|upvar) `\.?([^`]*)`: (\d+) bytes(?:.*?type: (.*))?$',l) or None
        if m: rows.append((int(m.group(2)),m.group(1),m.group(3) or ''))
    print('  '*depth+f'{size} {name[:170]}')
    for bytes_,field,kind in sorted(set(rows),reverse=True)[:6]:
        print('  '*depth+f'  .{field} {bytes_} {kind[:150]}')
    for bytes_,field,kind in sorted(set(rows),reverse=True)[:2]:
        if bytes_>8000: show(kind.strip('`'),depth+1)
pick=[n for n in blocks if n.startswith(sys.argv[2])]
if pick: show(max(pick,key=lambda n:blocks[n][0]),0)
