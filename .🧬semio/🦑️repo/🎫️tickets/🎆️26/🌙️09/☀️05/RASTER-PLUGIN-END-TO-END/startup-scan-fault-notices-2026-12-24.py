import re,sys,pathlib
pair=re.compile(r'\(\s*"([^"]*)",\s*(?:semio_ui_locale::)?LocalizedLabel::native\(\s*"((?:[^"\\]|\\.)*)",\s*"((?:[^"\\]|\\.)*)"\s*\)',re.S)
for f in sys.argv[1:]:
    s=pathlib.Path(f).read_text(); rows=pair.findall(s); seen=set()
    print(f.split('/')[-3:],len(rows),'LocalizedLabel count',s.count('LocalizedLabel::native'))
    for c,en,de in rows:
        seg=c.split('.')
        if len(seg)<3 or not all(re.fullmatch(r'[a-z][a-z0-9]*(-[a-z0-9]+)*',x) for x in seg): print('SYNTAX',c)
        if c in seen: print('DUP',c)
        seen.add(c)
        if not en.strip() or not de.strip(): print('BLANK',c)
        a=set(re.findall(r'\{([^{}]*)\}',en)); b=set(re.findall(r'\{([^{}]*)\}',de))
        if a!=b or ('{' in en+de and not a): print('PLACEHOLDER',c,a,b)
