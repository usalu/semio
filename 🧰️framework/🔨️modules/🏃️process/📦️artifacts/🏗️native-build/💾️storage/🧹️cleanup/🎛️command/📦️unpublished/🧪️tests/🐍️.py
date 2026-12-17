import json,sys,posixpath
out={}
for row in json.load(sys.stdin):
 x=row['input']; root=x['root']; image=x['image']
 out[row['id']]=(image.startswith('/') and posixpath.normpath(image)==image and root.startswith('/') and posixpath.normpath(root)==root and sorted(x['names'])==['fixed.dmg','m'] and x['authoredRust'] and x['calibrated'] and x['rootEmpty'] and x['sameDevice'] and x['nlink']==1 and x['format']=='asif' and x['receiptAbsent'] and x['publicationSettled'] and x['destinationAbsent'] and x['physicalBytes']<=x['maximumPhysicalBytes'] and all(r['image']!=image and all(m!=root and not m.startswith(root+'/') for m in r['mounts']) for r in x['rows']))
print(json.dumps(out))
