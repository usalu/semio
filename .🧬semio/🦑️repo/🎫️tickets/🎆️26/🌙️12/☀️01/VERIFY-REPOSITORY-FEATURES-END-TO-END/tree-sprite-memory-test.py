"""🧪 Compare real sprite capture against Pillow's alpha bounds without rendering."""
import ast
import json
import unittest
from pathlib import Path
from types import SimpleNamespace
import numpy as np
from PIL import Image

path = Path("🎓️teaching/🏛️architecture/🏢️nakagin/🎨️visuals/🖼️sprites.py")
node = next(x for x in ast.parse(path.read_text()).body if isinstance(x, ast.FunctionDef) and x.name == "capture")

class Sprite:
    def __init__(self, pixels):
        self.pixels = pixels
    def stretch_to_fit_width(self, value):
        self.width = value
        return self
    def stretch_to_fit_height(self, value):
        self.height = value
        return self
    def move_to(self, value):
        self.center = value
        return self

class Snapshot:
    def __init__(self, box, pixels):
        self.box, self.pixels = box, pixels
    def install(self, camera):
        pass
    def region(self, drawing, camera):
        return self.box
    def render(self, drawing, camera, box):
        return self.pixels.copy()

class NumpyProbe:
    def __init__(self):
        self.zeros_calls = []
    def __getattr__(self, name):
        return getattr(np, name)
    def zeros(self, shape, dtype):
        self.zeros_calls.append(shape)
        return np.zeros(shape, dtype)

class Drawing:
    def get_center(self):
        return np.array([3, 4, 0])

class SpriteCaptureTest(unittest.TestCase):
    def test_pixel_bounds_and_camera_position_match_pillow(self):
        cases = json.loads((Path(__file__).parent / "tree-sprite-cases.json").read_text())
        for case in cases:
            with self.subTest(case=case["label"]):
                rgba = np.zeros((7, 9, 4), dtype=np.uint8)
                if case["alpha_box"]:
                    x0, y0, x1, y1 = case["alpha_box"]
                    rgba[y0:y1, x0:x1] = (5, 37, 123, 241)
                camera = SimpleNamespace(pixel_height=60, pixel_width=100, frame_height=6, frame_width=10, frame_center=np.zeros(3), _sprite_display=True)
                probe, snap = NumpyProbe(), Snapshot(tuple(case["region"]), rgba)
                scope = {"np": probe, "_snapshot": snap, "Sprite": Sprite, "types": None}
                exec(compile(ast.fix_missing_locations(ast.Module(body=[node], type_ignores=[])), str(path), "exec"), scope)
                sprite = scope["capture"](Drawing(), camera)
                self.assertNotIn((60, 100, 4), probe.zeros_calls)
                reference = Image.fromarray(rgba).getchannel("A").getbbox()
                if reference is None:
                    self.assertEqual(sprite.pixels.shape, (1, 1, 4))
                    np.testing.assert_array_equal(sprite.center, [3, 4, 0])
                else:
                    x0,y0,x1,y1 = reference
                    np.testing.assert_array_equal(sprite.pixels, rgba[y0:y1,x0:x1])
                    self.assertAlmostEqual(sprite.width,(x1-x0)*0.1)
                    self.assertAlmostEqual(sprite.height,(y1-y0)*0.1)
                    np.testing.assert_allclose(sprite.center, [((10+x0+10+x1)/200-.5)*10, (.5-(20+y0+20+y1)/120)*6, 0])

if __name__ == "__main__":
    unittest.main()
