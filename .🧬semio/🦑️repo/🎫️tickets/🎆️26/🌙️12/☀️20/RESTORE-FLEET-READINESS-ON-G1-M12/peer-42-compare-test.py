import base64, hashlib, importlib.util, pathlib, sys

sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location('compare', pathlib.Path(__file__).with_name('peer-42-compare.py'))
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
data = b'peer test'
row = {'base64': base64.b64encode(data).decode(), 'bytes': len(data), 'sha256': hashlib.sha256(data).hexdigest()}
assert module.checked(row) == row['sha256']
row['bytes'] += 1
try:
    module.checked(row)
except ValueError:
    pass
else:
    raise AssertionError('bad size accepted')
print('peer hash fixture passed')
