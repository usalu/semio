import importlib.util,tempfile
from pathlib import Path
s=importlib.util.spec_from_file_location('task',Path(__file__).with_name('svg-task-oracle.py'));m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def svg(swapped=False,gap=16):
 h=20*80+19*gap;rect=''.join(f'<rect y="{i*(80+gap)}" width="100" height="80" fill="{("blue" if i%2==0 else "red") if swapped else ("red" if i%2==0 else "blue")}"/>' for i in range(20));return f'<svg xmlns="http://www.w3.org/2000/svg" width="100" height="{h}" viewBox="0 0 100 {h}">{rect}</svg>'.encode()
with tempfile.TemporaryDirectory(dir=Path(__file__).parent/'🗑️generated') as d:
 p=Path(d);m.fixture(p/'source.pdf');f=p/'out.svg';f.write_bytes(svg());m.svg(f)
 for bad in (svg(True),svg(gap=0),b'<bad>'):
  f.write_bytes(bad)
  try:m.svg(f)
  except Exception:continue
  raise AssertionError('bad SVG passed')
print('20-page two-reader fixture and SVG positive and negative controls passed')
