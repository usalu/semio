import json,os,subprocess,sys
R='/Users/ueli/Documents/semio'; C='/Users/ueli/.l/3f08/c/6eded833ff20'
r=json.load(open(sys.argv[1])); n={'cut':0,'head':0,'skip':0}
for k in ('live_missing_cut_eq','live_missing_cut_diff'):
    for p,oid in r[k]:
        d=os.path.join(R,p)
        if os.path.lexists(d): n['skip']+=1; continue
        os.makedirs(os.path.dirname(d),exist_ok=True)
        if k.endswith('diff'): data=open(os.path.join(C,p),'rb').read(); n['cut']+=1
        else: data=subprocess.run(['git','-C',R,'cat-file','blob',oid],capture_output=True,check=True).stdout; n['head']+=1
        with open(d,'xb') as f: f.write(data)
print(n)
