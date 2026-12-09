"""🔬️ Aggregates `[guest-profile]` lines of a server stderr file and names the busiest functions from the wasm name section: python3 profile-names.py stderr.txt module.wasm [skip_lines] [take_lines]"""
import sys, re, collections
d = open(sys.argv[2], 'rb').read()
def leb(i):
    r = 0; s = 0
    while True:
        b = d[i]; i += 1; r |= (b & 0x7f) << s; s += 7
        if b < 0x80: return r, i
i = 8; names = {}; nimp = 0
while i < len(d):
    sid = d[i]; i += 1; sz, i = leb(i); end = i + sz
    if sid == 0:
        l, j = leb(i); title = d[j:j + l]
        if title == b"name":
            j += l
            while j < end:
                sub = d[j]; j += 1; ssz, j = leb(j); sub_end = j + ssz
                if sub == 1:
                    n, k = leb(j)
                    for _ in range(n):
                        idx, k = leb(k); ln, k = leb(k); names[idx] = d[k:k + ln].decode(errors="replace"); k += ln
                j = sub_end
    i = end
lines = [l for l in open(sys.argv[1], errors="ignore") if "[guest-profile]" in l]
lines = lines[int(sys.argv[3]) if len(sys.argv) > 3 else 0:]
if len(sys.argv) > 4: lines = lines[:int(sys.argv[4])]
total = collections.Counter()
for l in lines:
    for f, c in re.findall(r"f(\d+)=(\d+)", l): total[int(f)] += int(c)
grand = sum(total.values())
print(len(lines), "lines", len(names), "names")
for f, c in total.most_common(40): print(f"{c/grand*100:5.1f}% f{f} {names.get(f, '?')[:150]}")
