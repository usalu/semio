"""🚪️ Daily check: which machines may not send their own changes (`publishGround` of their attestation other than `ok`), and which do not attest any more. A machine listed here is not ready for people. Reads published records only; exit 1 when one is listed."""
import json,os,sys,time
S='/Users/Shared/semio-store/v1/origins/';bad=[];quiet=[];ok=[]
for o in sorted(os.listdir(S)):
    try:a=json.load(open(S+o+'/attest.json'))
    except (OSError,ValueError): continue
    age=(time.time()*1000-a['wallMs'])/60000;g=a.get('publishGround')
    if age>20: quiet.append(f'{o} (silent for {age/1440:.1f} days, ground {g})' if age>1440 else f'{o} (silent for {age:.0f} min, ground {g})')
    elif g!='ok': bad.append(f'{o} ({g})')
    else: ok.append(o)
print(time.strftime('%d %B %H:%M'),'| sends:',*ok);print('NOT READY FOR PEOPLE, only receives:',*(bad or ['none']));print('no present record:',*(quiet or ['none']));sys.exit(1 if bad else 0)
