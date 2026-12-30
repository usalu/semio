import os,sys,json,shutil,subprocess
h=os.path.expanduser('~');d=h+'/.frz/site-1228/deploy';o=h+'/.frz/'+sys.argv[1]
tr=json.load(open(d+'/release.json'))['trees']
for x in os.listdir(d):
    if os.path.isdir(d+'/'+x) and '/'+x+'/' not in tr: shutil.rmtree(d+'/'+x);print('old',x)
if os.path.isdir(o): shutil.rmtree(o)
subprocess.run(['cp','-cR',d,o],check=True);print(tr[-1])
