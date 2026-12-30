import importlib.util, io, pathlib, tempfile, zipfile
import pymupdf
p = pathlib.Path(__file__).with_name('png-repeat-zip-oracle.py')
s = importlib.util.spec_from_file_location('oracle', p); m = importlib.util.module_from_spec(s); s.loader.exec_module(m)
def png(colour):
    image = pymupdf.Pixmap(pymupdf.csRGB, (0,0,2,2), False)
    image.clear_with(colour)
    return image.tobytes('png')
with tempfile.TemporaryDirectory(dir=pathlib.Path(__file__).parent / '🗑️generated') as d:
    path = pathlib.Path(d) / 'test.zip'
    def make(names):
        with zipfile.ZipFile(path, 'w') as z:
            for name, value in zip(names, [30,200,30]): z.writestr(name,png(value))
    make(['page-2.png','page-1.png','page-2-2.png']); m.check(path)
    make(['page-2.png','page-1.png','page-2.png'])
    try: m.check(path)
    except AssertionError: pass
    else: raise AssertionError('duplicate accepted')
print('positive and duplicate-name negative passed')
