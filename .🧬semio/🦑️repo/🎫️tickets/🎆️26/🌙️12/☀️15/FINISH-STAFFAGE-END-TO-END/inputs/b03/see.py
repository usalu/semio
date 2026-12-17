"""Look: python3 see.py <cat> <slug> <scale> [rows-step] [groups: name=regex,...] -> picture of the body casts and row spans"""
import sys,os,re,importlib.util
from shapely import affinity
H=os.path.dirname(os.path.abspath(__file__))
spec=importlib.util.spec_from_file_location("board",os.path.join(H,"..","..","🧰️b03_board.py")); B=importlib.util.module_from_spec(spec); spec.loader.exec_module(B)
cat,slug,k=sys.argv[1:4]; step=float(sys.argv[4]) if len(sys.argv)>4 else 0
groups=[g.split('=') for g in sys.argv[5].split(',')] if len(sys.argv)>5 else [('all','.')]
a=B.Asset(cat,slug); d=a.asset; body=d['volumes'][k]['body']
pose=d['presentation']['defaultPose']
if d['poses'][0]['id']!=pose or next(p for p in d['poses'] if p['id']==pose)['bones']: a.pose(pose,body); print('pose',pose,'lift',round(a.lift,4))
layers=[]; dx=0
cols=[(40,140,60),(150,90,40),(200,60,60),(60,60,200),(120,120,120)]
for v in B.VIEWS:
    whole=a.cast(body,v); print('==',v,B.box(whole))
    for i,(name,rx) in enumerate(groups):
        sel=[s for s in body if re.search(rx,s['id'])]
        if not sel: continue
        g=a.cast(sel,v); print(' ',name,len(sel),B.box(g))
        if step:
            for r in B.rows(g,step,vertical=(v=='plan')): print('    ',r)
        layers.append((affinity.translate(g,dx-g.bounds[0]*0-whole.bounds[0]),cols[i%5]))
    dx+=whole.bounds[2]-whole.bounds[0]+0.15
B.picture(os.path.join(H,slug+'-body-'+k+'.png'),layers,cell=float(os.environ.get('CELL','0.005')),zoom=int(os.environ.get('ZOOM','1')))
