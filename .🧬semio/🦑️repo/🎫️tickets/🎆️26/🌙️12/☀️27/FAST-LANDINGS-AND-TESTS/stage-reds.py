"""🚦️ The result per file of a `repo stage test` log; nested runs of fixtures inside a file are not counted (the last summary of a file counts). Usage: python3 -I stage-reds.py <log>"""
import re,sys
t=open(sys.argv[1],encoding='utf8',errors='replace').read();red=done=0
parts=re.split(r'^\[stage\] (?=\(\d+/\d+\))',t,flags=re.M)[1:]
for at,x in enumerate(parts):
    h=x.split('\n',1)[0];a=re.findall(r'^ *(\d+) pass$',x,re.M);b=re.findall(r'^ *(\d+) fail$',x,re.M)
    if not b: print('running' if at==len(parts)-1 and 'exit ' not in x[-200:] else 'NO RESULT',h.split(' ')[0],h[-60:]);continue
    done+=1
    if b[-1]!='0': red+=1;print('RED',h.split(' ')[0],h.split('🏗️build/')[-1][-80:],a[-1:],b[-1],[l[:150] for l in re.findall(r'^\(fail\) (.*)$',x,re.M)][-int(b[-1]):][:4])
print('done',done,'red',red)
