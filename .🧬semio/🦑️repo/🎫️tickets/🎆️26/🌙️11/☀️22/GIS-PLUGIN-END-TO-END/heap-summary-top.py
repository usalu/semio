import json,glob,sys
for f in sorted(glob.glob(sys.argv[1]+'/slice-heap-*.json')):
    d=json.load(open(f))
    print(f.split('/')[-1],{k:d[k] for k in d if k in('pid','heapMegabytes','heapUsedMegabytes','externalMegabytes','rssMegabytes','nodes','totalBytes')})
    for title,key,field in (("CLASSES","classes","name"),("RETAINERS","retainers","retainer"),("PATHS","retainerPaths","path")):
        print(title)
        for r in d[key][:14]: print(" ",r[field][:200],r['count'],round(r['bytes']/1048576),"MB")
