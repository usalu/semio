"""🧪 Exercise both overlay lanes and failure retirement with field-level receipts."""
from pathlib import Path
from unittest.mock import patch
ticket=Path(__file__).resolve().parent
runner=ticket/"check-canvas-typed-layer-sequence-dec13.py"
body=runner.read_text()
original=Path.read_text
def read(path,*args,**kwargs):
 if path==ticket/"canvas-typed-layer-sequence-dec13.rs":
  return original(ticket/"canvas-typed-layer-read-receipt-dec13.rs",*args,**kwargs)
 return original(path,*args,**kwargs)
with patch.object(Path,"read_text",read):
 exec(compile(body,str(runner),"exec"),{"__name__":"__main__","__file__":str(runner)})
