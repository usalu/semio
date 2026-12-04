import json, os, statistics, subprocess, sys, time

before,after,store=sys.argv[1:]
now=str(time.time_ns()//1_000_000)
samples={'before':[],'after':[]}
for run in range(4):
    ordered=[('before',before),('after',after)]
    if run%2:ordered.reverse()
    for tag,binary in ordered:
        start=time.monotonic()
        outcome=subprocess.run([binary,'--read-fleet','rates',store,now],input=os.getcwd().encode(),capture_output=True,timeout=12)
        frames=[json.loads(line) for line in outcome.stdout.splitlines()]
        rows=[frame for frame in frames if frame['type']=='origin']
        entry=dict(run=run,source=tag,ms=round(1000*(time.monotonic()-start),1),complete=bool(frames and frames[-1].get('complete')),origins=sum(row.get('totals') is not None for row in rows),reused=sum(row.get('reusedMinuteRing',False) for row in rows))
        samples[tag].append(entry)
        print(json.dumps(entry),flush=True)
print(json.dumps({tag:dict(warmMedianMs=statistics.median(sample['ms'] for sample in sequence[1:]), complete=sum(sample['complete'] for sample in sequence)) for tag,sequence in samples.items()}))
