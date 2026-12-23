"""💥 Groups a test log's panics by place and message: python3 panics.py <log>"""
import collections, re, sys
c = collections.defaultdict(list); L = open(sys.argv[1], encoding='utf8', errors='replace').read().split('\n')
for i, l in enumerate(L):
    m = re.match(r"thread '([^']+)' \(\d+\) panicked at (.+)", l)
    if m: c[(m[2][-90:], re.sub(r'\d+', 'N', ' '.join(L[i + 1:i + 4]).split('note: run')[0][:260]))].append(m[1][-90:])
for k, v in sorted(c.items(), key=lambda x: -len(x[1])): print(len(v), k[0], '::', k[1], '|', v[0])
