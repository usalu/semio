import re,os
for root,_,files in os.walk('.'):
    if '🧪' in root or 'test' in root or '⚖️laws' in root: continue
    for f in files:
        if not f.endswith('.rs'): continue
        s=open(os.path.join(root,f),encoding='utf-8').read()
        for m in re.finditer(r'StepContext::(?:new|with_payload_ledger|with_payload_authority)\(',s):
            d,i=1,m.end()
            while d and i<len(s):
                d+={'(':1,')':-1}.get(s[i],0);i+=1
            a=s[m.end():i-1]
            last=[x for x in a.split(',') if x.strip()]
            last=last[-2:] if 'authority' in m.group() else last[-1:]
            line=s.count('\n',0,m.start())+1
            print(root[-50:],line,'|'.join(x.strip()[-60:] for x in last))
