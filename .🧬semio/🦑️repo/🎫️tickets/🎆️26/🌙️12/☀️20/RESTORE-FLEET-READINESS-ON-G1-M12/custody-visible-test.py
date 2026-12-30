import importlib.util, pathlib, sys

sys.dont_write_bytecode = True
p = pathlib.Path(__file__).with_name('custody-visible.py')
spec = importlib.util.spec_from_file_location('visible', p)
m = importlib.util.module_from_spec(spec)
spec.loader.exec_module(m)
rows = m.parse(b' M tracked\0?? new file\0R  renamed\0old name\0 D deleted\0')
assert rows == [(' M', 'tracked', None), ('??', 'new file', None), ('R ', 'renamed', 'old name'), (' D', 'deleted', None)]
try:
    m.parse(b'?? ../outside\0')
except ValueError:
    pass
else:
    raise AssertionError('unsafe path accepted')
print('visible-status fixture passed')
