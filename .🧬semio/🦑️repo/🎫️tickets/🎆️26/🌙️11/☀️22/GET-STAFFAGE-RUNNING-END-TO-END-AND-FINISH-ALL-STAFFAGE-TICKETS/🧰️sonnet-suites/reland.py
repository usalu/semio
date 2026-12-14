import os,sys
root='/Users/ueli/Documents/semio/'
L=root+'.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🧰️sonnet-suites/landing/'
n=d=0
for dp,_,fn in os.walk(L):
    for f in fn:
        p=os.path.join(dp,f);rel=os.path.relpath(p,L)
        if not rel.startswith(('🎓️teaching/','🧰️framework/')):continue
        t=root+rel;b=open(p,'rb').read()
        if not os.path.isfile(t) or open(t,'rb').read()!=b:
            d+=1;print('reland',rel[-100:])
            if '--apply' in sys.argv:open(t,'wb').write(b)
        n+=1
print(n,d)
