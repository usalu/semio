# 📏️ The units, seconds and split of each cold-open log: python3 digest-split.py <server.log …>
import re,sys
def number(line,key):
    found=re.search(key+r'=(\d+)',line)
    return int(found[1]) if found else 0
for path in sys.argv[1:]:
    lines=open(path,errors='ignore').read().split('\n')
    rows=[l for l in lines if '[load-units] load' in l and ' enters ' in l]
    polls=[l for l in lines if re.search(r'\[load-trace\] poll \d+ at',l)]
    if not rows or not polls:
        print(path,'no trace'); continue
    last=rows[-1]; total=re.search(r' (\d+)/(\d+) ',polls[-1])[1]; at=re.search(r'at ([0-9.]+)s',polls[-1])[1]
    before=next((number(l,'replaced') for l in rows if 'BeginMember' in l),0)
    fold=int(re.search(r'fold=(\d+)',last)[1])
    hydration=number(last,'completed')-number(last,'decoded')+number(last,'moves')+fold
    print(f"{path.split('/')[-2]}: {total} units, {at} s in the load, {len(polls)} polls: decoder {number(last,'decoded')}, hydration {hydration}, stages {number(last,'stage')}, replacement {before} before the members + {number(last,'replaced')-before} after")
