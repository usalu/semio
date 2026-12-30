"""🎨 Check the independent graphic fixture and reject false evidence."""
import pathlib, sys
import pymupdf
import importlib.util
spec = importlib.util.spec_from_file_location("visual_oracle", pathlib.Path(__file__).with_name("compare-visual-oracle.py"))
m = importlib.util.module_from_spec(spec)
spec.loader.exec_module(m)
d = pathlib.Path(sys.argv[1])
d.mkdir(parents=True, exist_ok=True)
a, b = d / "before.pdf", d / "after.pdf"
m.build(a, False)
m.build(b, True)
assert m.check(a, b)["pixelsChanged"] == 2400

def refused(first, second):
 try:
  m.check(first, second)
 except AssertionError:
  return
 raise AssertionError("invalid comparison was accepted")

refused(a, a)
refused(b, a)
doc = pymupdf.open(b)
doc[0].draw_rect(m.NEIGHBOR, color=None, fill=(1, 1, 0), overlay=True)
c = d / "bad-neighbor.pdf"
doc.save(c)
doc.close()
refused(a, c)
print("visual fixture positive and three negative controls passed")
