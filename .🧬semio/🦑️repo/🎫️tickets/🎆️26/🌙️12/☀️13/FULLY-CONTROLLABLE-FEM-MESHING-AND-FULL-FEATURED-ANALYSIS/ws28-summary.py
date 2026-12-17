import re,sys
for path in sys.argv[1:]:
    print('##',path.split('/')[-1])
    cur=None
    for l in open(path,encoding='utf-8',errors='replace').read().split('\n'):
        m=re.match(r'\s+Running (.*?)\((.*?)\)',l)
        if m: print('RUN',m.group(2).split('\\')[-1][:70])
        if l.startswith('test result') or re.match(r'test .* FAILED',l) or l.startswith('error') or l.startswith('exit'): print('   ',l[:170])
