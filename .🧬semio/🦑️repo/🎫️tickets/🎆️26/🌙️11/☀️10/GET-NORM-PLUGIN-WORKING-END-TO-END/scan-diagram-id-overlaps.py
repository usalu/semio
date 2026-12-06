import re, subprocess, sys
files = subprocess.run(["grep", "-rl", "-E", "Series::(Polyline|Polygon|Band|Scatter|Limit|Section|Ray|Surface3)", "✏️s", "--include=*.rs"], capture_output=True, text=True).stdout.split("\n")
for f in filter(None, files):
    t = open(f, encoding="utf-8").read()
    ser = set(re.findall(r'Series::\w+\s*\{\s*id:\s*"([^"{}]+)"', t))
    mk = set(re.findall(r'(?:markers\.push\(\w+\(|Marker\s*\{\s*id:\s*)"([^"{}]+)"', t)) | set(re.findall(r'point\("([^"{}]+)"', t))
    nt = set(re.findall(r'Annotation\w*\s*\{\s*id:\s*"([^"{}]+)"', t))
    o = (ser & mk) | (ser & nt) | (mk & nt)
    if o: print(f, sorted(o))
