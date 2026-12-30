import re,sys
"""🔎️ Prints only the error diagnostics of a cargo log. / Gibt nur die Fehlerdiagnosen eines Cargo-Protokolls aus."""
blocks=re.split(r'\n(?=(?:error|warning)(?:\[E\d+\])?:)',open(sys.argv[1],encoding='utf-8').read())
out=[b for b in blocks if b.startswith('error')]
print(len(out))
for b in out: print(b.strip()[:int(sys.argv[2]) if len(sys.argv)>2 else 700].replace('🧰️framework/','¤'));print()
