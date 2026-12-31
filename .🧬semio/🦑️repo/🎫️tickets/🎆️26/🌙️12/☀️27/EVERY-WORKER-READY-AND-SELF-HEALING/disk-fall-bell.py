"""🔔 Rings when one machine's free disk is below <floor> GiB, or fell by <drop> GiB within ten minutes; prints what its published partitions gained since the start. Reads only. Usage: disk-fall-bell.py <g1-m10> <floor> <drop> <hours>"""
import json,sys,time
m,floor,drop,hours=sys.argv[1],float(sys.argv[2]),float(sys.argv[3]),float(sys.argv[4]);O=f'/Users/Shared/semio-store/v1/origins/{m}/';G=2**30
def J(n):
    try:return json.load(open(O+n))
    except (OSError,ValueError):return None
first=None;rows=[];end=time.time()+hours*3600
while time.time()<end:
    h=J('host.json');p=J('partitions.json');first=first or p
    if h and (not rows or rows[-1][0]!=h['atMs']):
        rows=[r for r in rows if h['atMs']-r[0]<=600000]+[(h['atMs'],h['disk']['freeBytes']/G)];free=rows[-1][1];high=max(r[1] for r in rows)
        if free<floor or high-free>=drop:
            print(time.strftime('%T'),m,f'RING free {free:.1f} GiB, ten-minute high {high:.1f}');g=J('grants.json') or {};print('running',[(t.get('operation'),t.get('label'),t.get('priority'),t.get('ageSeconds')) for t in g.get('top',[])])
            if first and p:
                A={x['name']:x['allocatedBytes'] for x in first['partitions']};print('partitions since start',[(x['name'],round((x['allocatedBytes']-A.get(x['name'],0))/G,2),'partial' if x['partial'] else '') for x in p['partitions'] if abs(x['allocatedBytes']-A.get(x['name'],0))>3e7])
            sys.exit()
    time.sleep(15)
print('no ring')
