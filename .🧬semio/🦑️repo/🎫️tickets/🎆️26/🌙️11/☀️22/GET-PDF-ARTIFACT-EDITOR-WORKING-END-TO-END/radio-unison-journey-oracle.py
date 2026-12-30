import hashlib, importlib.util, json, pathlib, sys
p=pathlib.Path(__file__).with_name('radio-unison-oracle.py');s=importlib.util.spec_from_file_location('radio',p);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
mode,path,kind,state=sys.argv[1:];path=pathlib.Path(path);unison=kind=='unison';selected={'first':{0},'second':{1},'both':{0,1}}[state]
if mode=='fixture': path.write_bytes(m.build(unison,selected))
data=path.read_bytes();actual=m.check(data,unison,selected)
print(json.dumps({'bytes':len(data),'sha256':hashlib.sha256(data).hexdigest(),'states':actual,'unison':unison,'readers':['pypdf','pymupdf']}))
