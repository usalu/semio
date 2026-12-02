import json,sys
for f in sys.argv[1:]:
    r=json.load(open(f));u=r['run'];fl=u['failures']
    print("==",f.split('/')[-1],"hub",u['hubReceipt']['wasmSha256'][:12],"ran %s/%s passed=%s"%(u['ranSteps'],u['expectedSteps'],u['passed']))
    for x in fl: print("  ",x[:420].replace("\n"," "))
