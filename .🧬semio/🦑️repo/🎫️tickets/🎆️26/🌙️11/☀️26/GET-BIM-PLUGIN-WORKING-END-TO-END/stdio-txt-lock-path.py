from pathlib import Path
from collections import deque
import tomllib

root=Path('/Users/ueli/.lv/o/3f08/c/00ca4b76b6b5')
packages=tomllib.loads((root/'🌎️hub/Cargo.lock').read_text())['package']
graph={row['name']:[dep.split(' ')[0] for dep in row.get('dependencies',[])] for row in packages}
start='semio-hub-bim-component';target='semio-s-artifact-stdio-txt-tests'
todo=deque([[start]]);seen={start}
while todo:
 path=todo.popleft()
 if path[-1]==target:
  print(' -> '.join(path));break
 for dep in graph.get(path[-1],[]):
  if dep not in seen:seen.add(dep);todo.append(path+[dep])
else:raise SystemExit('no lock path')

import json
graph=json.loads(Path('.cache/b/r/m/components/runs/wxIiVLR/l/unit-graph-prototype-00-lean.json').read_text())
units=graph['units'];todo=deque([[graph['roots'][0]]]);seen={graph['roots'][0]}
while todo:
 path=todo.popleft()
 if units[path[-1]]['target']['name']=='semio_s_artifact_stdio_txt_tests':
  print('actual Cargo unit graph: '+' -> '.join(units[i]['target']['name'] for i in path));break
 for dep in units[path[-1]]['dependencies']:
  i=dep['index']
  if i not in seen:seen.add(i);todo.append(path+[i])
else:raise SystemExit('no actual unit graph path')

todo=deque([[graph['roots'][0]]]);seen={graph['roots'][0]}
while todo:
 path=todo.popleft()
 if units[path[-1]]['target']['name']=='semio_s_artifact_stdio_txt_tests':
  print('without csv snapshot -> txt: '+' -> '.join(units[i]['target']['name'] for i in path));break
 for dep in units[path[-1]]['dependencies']:
  i=dep['index']
  if units[path[-1]]['target']['name']=='semio_s_artifact_stdio_csv_snapshot' and units[i]['target']['name']=='semio_s_artifact_stdio_txt':continue
  if i not in seen:seen.add(i);todo.append(path+[i])
else:print('without csv snapshot -> txt: no route in recorded unit graph')
