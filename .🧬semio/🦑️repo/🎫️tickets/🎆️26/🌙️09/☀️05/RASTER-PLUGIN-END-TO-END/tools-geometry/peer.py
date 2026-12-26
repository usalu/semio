import json,subprocess,sys,hashlib,base64,os
B=''
F=['🧰️framework/🔨️modules/🔲️pixels/🎛️adjust/🟦️.ts','🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/✍️editing/🟦️.tsx','🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/✍️editing/🖌️tools/🟦️.ts','🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/✍️editing/🖌️tools/🧪️tests/🟦️.ts','🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/✍️editing/🧪️tests/🖱️selection-focus/🟦️.tsx']
for o in ['g1-server','g1-m14']:
    r=subprocess.run(['repo','fleet','mesh','call',o,'read','--json','--input='+json.dumps({'paths':[B+f for f in F]},ensure_ascii=False)],capture_output=True,text=True)
    try:
        d=json.loads(r.stdout.strip().splitlines()[-1]) if r.stdout.strip() else {}
        def find(x):
            if isinstance(x,dict):
                if 'rows' in x: return x
                for v in x.values():
                    y=find(v)
                    if y: return y
        try: d=json.loads(r.stdout)
        except Exception: pass
        x=find(d)
        rows=x['rows']
        for row in rows:
            p=row['path']; here=open(p,'rb').read()
            same=hashlib.sha256(here).hexdigest()==row.get('sha256')
            import datetime
            print(o,p[len(B):],'same' if same else 'DIFF peer %d@%s local %d@%s'%(row.get('bytes',0),datetime.datetime.fromtimestamp(row.get('mtimeMs',0)/1000),len(here),datetime.datetime.fromtimestamp(os.path.getmtime(p))))
            if not same and 'base64' in row: open('/private/tmp/claude-501/s/410251243752/scratchpad/%s-%d'%(o,F.index(p[len(B):])),'wb').write(base64.b64decode(row['base64']))
        print('rest/refused',x.get('rest'))
    except Exception as e:
        print(o,'ERR',e,r.stdout[:600],r.stderr[:600])
