SEMIO_LANGUAGE=en repo tools exec --light bun -- run "$(dirname "$0")/link-architect-entry.ts" 2>/dev/null | python3 -c "
import sys,re,os
for l in sys.stdin:
    l=l.rstrip()
    m=re.match(r'missing export (\S+) in (.*)',l)
    if m: print(m[2]+'\t'+m[1]); continue
    m=re.match(r'no file (\S+) from (.*)',l)
    if m: print(m[2]); print(os.path.normpath(os.path.dirname(m[2])+'/'+m[1])); continue
    m=re.match(r'unresolved (\S+) from (.*)',l)
    if m: print(m[2])
    elif 'problems' in l: print(l,file=sys.stderr)
"
