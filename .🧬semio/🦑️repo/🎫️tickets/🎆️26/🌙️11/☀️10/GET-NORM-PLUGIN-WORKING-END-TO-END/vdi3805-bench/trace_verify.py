import json,sys,importlib.util
A,NN=sys.argv[1:3]; sys.dont_write_bytecode=True
spec=importlib.util.spec_from_file_location('cg',NN+'/⚖️compliance/🧭️spec-trace/🧰️codegen/🐍️.py');cg=importlib.util.module_from_spec(spec);spec.loader.exec_module(cg)
d=json.load(open(A+'/🧭️spec-trace/🔣️.json',encoding='utf-8'))
print('problems',cg.verify('vdi3805',d),'items',len(d['items']),'twin equal',cg.render_rust(d)==open(A+'/🧭️spec-trace/🦀️.rs',encoding='utf-8').read())
