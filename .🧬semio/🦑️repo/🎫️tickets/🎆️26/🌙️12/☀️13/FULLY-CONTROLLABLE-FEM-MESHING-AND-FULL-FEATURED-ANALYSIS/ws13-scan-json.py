import json,sys,os
def walk(o,path,hits,pred):
    if isinstance(o,dict):
        if pred(o): hits.append(path)
        for k,v in o.items(): walk(v,path+'/'+k,hits,pred)
    elif isinstance(o,list):
        for i,v in enumerate(o): walk(v,path+f'[{i}]',hits,pred)
root=sys.argv[1]
for dp,dn,fn in os.walk(root):
    if 'node_modules' in dp: continue
    for f in fn:
        if f=='🔣️.json':
            p=os.path.join(dp,f)
            try: d=json.load(open(p,encoding='utf-8'))
            except Exception as e: continue
            h=[];walk(d,'',h,lambda o:isinstance(o.get('const'),str) and o.get('const')=='area')
            h2=[];walk(d,'',h2,lambda o:isinstance(o.get('properties'),dict) and 'fixed' in o['properties'] and 'nodeId' in o['properties'])
            h3=[];walk(d,'',h3,lambda o:isinstance(o.get('properties'),dict) and 'tx' in o['properties'] and 'rz' in o['properties'])
            if h or h2 or h3: print(p.replace(root,''),'\n  area:',h[:6],'\n  support:',h2[:6],'\n  tx/rz:',h3[:6])
