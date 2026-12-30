"""🧮️ Read only: room for one more unit on every machine from records in which bookings and memory belong together (record-grants.py), and the services the memory guard listed (record-subjects.py) with their CPU use in the window. Room = available - floor (15 % of the memory) - swap charge as the live policy has it - booked and not grown into, from the published top grants only, so it is an upper bound. Usage: python3 -I paired-room.py <grants.jsonl> <subjects.jsonl> <from HH:MM>"""
import collections,json,sys,time
day=time.strftime("%Y-%m-%d ");start=time.mktime(time.strptime(day+sys.argv[3],"%Y-%m-%d %H:%M"))*1000;FLOOR,TOTAL=2457,16384
q=lambda v,p:sorted(v)[int(p*(len(v)-1))];room=collections.defaultdict(list);avail=collections.defaultdict(list);un=collections.defaultdict(list)
for l in open(sys.argv[1]):
    r=json.loads(l)
    if r["t"]<start:continue
    charge=min(r["a"],int(TOTAL*.075),max(0,(r["s"] or 0)-TOTAL//4)//2);u=sum(max(0,g[6]-(g[4] or 0)) for g in r["g"])
    room[r["o"]].append(r["a"]-FLOOR-charge-u);avail[r["o"]].append(r["a"]);un[r["o"]].append(u)
print("machine records available booked-not-grown room(median, best tenth) share with 300 MB, with 1536 MB")
for o in sorted(room):
    v=room[o]
    if len(v)>9:print(o,len(v),q(avail[o],.5),q(un[o],.5),q(v,.5),q(v,.9),f"{100*sum(x>=300 for x in v)/len(v):.0f} % {100*sum(x>=1536 for x in v)/len(v):.0f} %")
P={}
for l in open(sys.argv[2]):
    r=json.loads(l)
    if r["t"]<start:continue
    for pid,kind,owner,mb,up,cpu in r["p"]:
        p=P.setdefault((r["o"],pid,owner),[r["t"],cpu,r["t"],cpu,mb,up]);p[2],p[3],p[4],p[5]=r["t"],cpu,max(p[4],mb),up
name=lambda o:"graph or front ("+o.split("implementation/")[1][:8]+")" if "implementation/" in o else "MCP server of a session (dev mcp stdio)" if "dev mcp stdio" in o else o[:60]
print("\nservices up over an hour, seen for at least 40 minutes: machine, what, MB, hours up, CPU seconds per hour")
rows=[(o,name(w),p[4],p[5]/3600,(p[3]-p[1])/((p[2]-p[0])/3.6e6)) for (o,_,w),p in P.items() if p[2]-p[0]>=2.4e6 and p[5]>3600]
for r in sorted(rows,key=lambda r:(r[0],r[4])):print(f"{r[0]} {r[1]} {r[2]} MB, {r[3]:.1f} h, {r[4]:.0f} s/h")
idle=collections.Counter()
for r in rows:
    if r[4]<36:idle[r[0]]+=r[2]
print("\nunder 1 % of a core in the window, MB per machine:",dict(idle))
