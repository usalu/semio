"""🖼️ For every Mac: the real blocks of each cache image (from the machine's own disk census, mesh verb `status`) beside its size on paper and the content (published `partitions.json`: sum less the image file). Asks one machine after the other, reads only. Usage: image-rooms.py <out.tsv>"""
import json,os,subprocess,sys,time
O='/Users/Shared/semio-store/v1/origins/g1-';G=2**30;T=lambda ms:time.strftime('%d. %H:%M',time.localtime(ms/1000));out=open(sys.argv[1],'w');out.write('machine\tcensus\timage\treal GiB\tpaper GiB\tcontent GiB\tempty but taken GiB\tcontent counted\n')
for n in range(1,23):
    m=f'm{n:02d}'
    try:p=json.load(open(O+m+'/partitions.json'));fresh=time.time()-p['atMs']/1000<7200
    except (OSError,ValueError):continue
    if not fresh:continue
    try:
        t=subprocess.run(['repo','fleet','mesh','call','g1-'+m,'status','--json'],capture_output=True,text=True,timeout=40,env={**os.environ,'SEMIO_LANGUAGE':'en'}).stdout;r=json.JSONDecoder().raw_decode(t[t.find('{'):])[0];c=r.get('result',r)['disk']['census']
    except (subprocess.TimeoutExpired,ValueError,KeyError,TypeError):print(m,'no answer');continue
    P={x['name']:x for x in p['partitions']}
    for i in c.get('images',[]):
        path=i['path']
        if not path.endswith('fixed.dmg') or i['bytes']<2e8:continue
        name=path.split('/.cache/b/')[1].split('/')[0] if '/Documents/semio/.cache/b/' in path else None;x=P.get(name) if name else None;size=next((h['bytes'] for h in x['top'] if h['path'].endswith('fixed.dmg')),None) if x else None
        content=(x['allocatedBytes']-size) if x and size else None;row=[m,T(c['updatedMs']),path.replace('/Users/ueli/','~/'),f"{i['bytes']/G:.2f}",f"{size/G:.1f}" if size else '-',f"{content/G:.2f}" if content is not None else '-',f"{(i['bytes']-content)/G:.2f}" if content is not None else '-',('partly' if x['partial'] else 'whole') if x else '-'];out.write('\t'.join(row)+'\n');print(' | '.join(row),flush=True)
