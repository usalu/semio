"""🎯 Check the guarded point-editing Canvas against the current mounted ABI."""
from pathlib import Path
import os
import sys

ticket=Path(__file__).parent.resolve()
source=ticket/"check-peer-editor-mount-abi-dec13.py"
body=source.read_text().replace("draw-editor-mounted-peer-dec13.zip","draw-editor-point-selection-integrated-dec13.zip").replace("b1ab0ea3d130de2ca0bc57abc6380e2238f6c933ec47309e8ac548564260dba4","e6d7a122019411fc1ff3a01de0cf6ab1fcd1fcbe949f8058179e86119b323da5").replace('out = generated / "ec"', 'out = generated / "eo"')
os.environ["DRAW_SURFACE_SCENE_ABI"]=str(ticket/"🗑️generated/ec")
sys.argv=[str(source),"editor-canvas"]
exec(compile(body,str(source),"exec"),{"__file__":str(source),"__name__":"__main__"})
