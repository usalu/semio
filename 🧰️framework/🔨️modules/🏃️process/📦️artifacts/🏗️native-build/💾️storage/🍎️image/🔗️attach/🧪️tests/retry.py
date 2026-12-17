import json,sys
print(json.dumps({row['id']:('diskutil' if bytes(row['header'],'ascii')==b'shdw' else 'hdiutil') for row in json.load(sys.stdin)}))
