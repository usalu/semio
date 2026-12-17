import io,json,os,shlex,sys
from pathlib import Path
ticket=Path(sys.argv[1])
generated=ticket/'🗑️generated'
scan=ticket/'check-draw-path-bases-dec12.py'
prefix='/st-agent-56583e/'
base=Path('.cache/b/r/m/u/l/p43afb/debug/build')
paths=set()
for package in ('semio-framework-pixels','semio-framework-pixels-codecs'):
    source,=base.glob(package+'/*/out/*.d')
    for item in shlex.split(source.read_text().splitlines()[0].split(': ',1)[1]):
        if prefix in item:
            paths.add(os.path.normpath(item.split(prefix,1)[1]))
scope={'snapshot':'1797043018788-000000-g1-server','paths':sorted(paths)}
body=scan.read_text().replace('scope_file, output = map(Path, sys.argv[1:])\nscope = json.loads(scope_file.read_text())',
    'output=archive_path')
body=body.replace('live = {path: reader["digest"](Path(path)) for path in sorted(paths)}','''def digest_live(path):
    try:
        return reader["digest"](Path(path))
    except PermissionError:
        return None
live = {path: digest_live(path) for path in sorted(paths)}''')
body=body.split('print(json.dumps({ key:')[0]+'''
for path in sorted(paths):
    row=entries.get(path,{})
    for event in sorted((candidate for candidate in matched if candidate["path"]==path),key=lambda candidate:candidate["hlc"]):
        row=event
    if row.get("sha256")!=live[path]:
        print("diff",path,"local",live[path],"peer",row.get("sha256"))
print("scanned",total,"events for",len(paths),"paths")
'''
exec(compile(body,str(scan),'exec'),{'__file__':str(scan),'archive_path':generated/'png-production-closure-bases.zip','scope':scope})
