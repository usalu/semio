"""🧪 Exercise actual stage and Tree cleanup methods without rendering."""
import ast
import gc
import unittest
import weakref
from pathlib import Path
from types import SimpleNamespace

root = Path.cwd()
stage_file = root / "🎓️teaching/🏛️architecture/🔀️morph/🎭️stage/🐍️.py"
tree_file = root / "🎓️teaching/🏛️architecture/🦗️grasshopper/🎬️clip/🌳️trees/🐍️.py"

def method(path, cls, name):
    """🔎 Compile one actual method with its original body."""
    module = ast.parse(path.read_text())
    owner = next(item for item in module.body if isinstance(item, ast.ClassDef) and item.name == cls)
    node = next(item for item in owner.body if isinstance(item, ast.FunctionDef) and item.name == name)
    unit = ast.Module(body=[node], type_ignores=[])
    scope = {"_engine": SimpleNamespace(Wait=lambda x: ("wait", x))}
    exec(compile(ast.fix_missing_locations(unit), str(path), "exec"), scope)
    return scope[name]

class Payload:
    def __init__(self):
        self.data = bytearray(16384)

class Endpoint:
    def __init__(self, value):
        self.value = value

class Registry:
    unbind = method(stage_file, "Stage", "unbind")
    def __init__(self):
        self._bound = {}
        self.document = self
    def transition(self, name, source=None, target=None):
        if source is None and target is None:
            return SimpleNamespace(source=SimpleNamespace(entity=name + ".source"), target=SimpleNamespace(entity=name + ".target"))
        self._bound[name + ".source"] = Endpoint(source)
        self._bound[name + ".target"] = Endpoint(target)
        return ("animation", name)
    def mobject(self, entity):
        return self._bound[entity].value

class Scene:
    _fly = method(tree_file, "Beat5_DataTrees", "_fly")
    _settle = method(tree_file, "Beat5_DataTrees", "_settle")
    def __init__(self):
        self.stage, self._born, self.removed = Registry(), [], []
    def remove(self, *items):
        self.removed.extend(weakref.ref(item) for item in items)

class CleanupTest(unittest.TestCase):
    def test_completed_flights_release_registry_and_preserve_removed_target(self):
        scene = Scene()
        for i in range(40):
            source, target = Payload(), Payload()
            old_source, old_target = weakref.ref(source), weakref.ref(target)
            animation = scene._fly(str(i), source, target)
            self.assertEqual(animation, ("animation", "trees." + str(i)))
            self.assertEqual(len(scene.stage._bound), 2)
            scene._settle()
            self.assertEqual(len(scene.stage._bound), 0)
            self.assertIs(scene.removed[-1](), target)
            del source, target
            gc.collect()
            self.assertIsNone(old_source())
            self.assertIsNone(old_target())
        self.assertEqual(len(scene.removed), 40)

    def test_unbind_is_idempotent_and_does_not_destroy_live_values(self):
        registry = Registry()
        value = Payload()
        registry._bound["x"] = Endpoint(value)
        registry.unbind("x")
        registry.unbind("x")
        self.assertEqual(len(value.data), 16384)

if __name__ == "__main__":
    unittest.main()
