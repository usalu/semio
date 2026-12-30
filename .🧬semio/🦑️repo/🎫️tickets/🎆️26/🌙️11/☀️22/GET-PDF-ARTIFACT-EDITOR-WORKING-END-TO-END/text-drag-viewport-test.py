"""🧪 Exercise displacement and neighbor negative controls."""
import importlib.util,pathlib,sys
s=importlib.util.spec_from_file_location('drag',pathlib.Path(__file__).with_name('text-drag-viewport-oracle.py'));m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
d=pathlib.Path(sys.argv[1]);d.mkdir(parents=True,exist_ok=True)
m.make(d/'source.pdf');m.make(d/'moved.pdf',40,30);m.make(d/'wrong-neighbor.pdf',40,30,20);m.make(d/'wrong-target.pdf',20,30)
m.check(d/'source.pdf',d/'moved.pdf',40,30)
for name in ('wrong-neighbor.pdf','wrong-target.pdf','source.pdf'):
 try:m.check(d/'source.pdf',d/name,40,30)
 except AssertionError:pass
 else:raise AssertionError('bad placement accepted: '+name)
print('two-reader placement and neighbor negatives passed')
