"""Adds the new ObservationV1 fields (peakChargedBytes = peakRssBytes, pressured = false) to ledger rows inside fixtures. usage: file..."""
import re, sys
pattern = re.compile(r'("v":\s*1,\s*"key":\s*"[^"]*",\s*)("peakRssBytes":\s*)(\d+)(,)(\s*)')
for path in sys.argv[1:]:
    text = open(path, encoding="utf-8").read()
    def fix(m):
        return f'{m.group(1)}{m.group(2)}{m.group(3)},{m.group(5)}"peakChargedBytes": {m.group(3)},{m.group(5)}"pressured": false,{m.group(5)}'
    new, n = pattern.subn(fix, text)
    if '"pressured"' in text: print("skip", path); continue
    open(path, "w", encoding="utf-8").write(new)
    print(path[-40:], n)
