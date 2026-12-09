"""📋 usage: stagefiles.py STAGE... prints the repo paths of the .ts files of the stages' trees, one per line"""
import os,sys
for st in sys.argv[1:]:
    for r,_,fs in os.walk(st+'/tree'):
        for f in fs:
            if f.endswith('.ts'):print(os.path.relpath(os.path.join(r,f),st+'/tree'))
