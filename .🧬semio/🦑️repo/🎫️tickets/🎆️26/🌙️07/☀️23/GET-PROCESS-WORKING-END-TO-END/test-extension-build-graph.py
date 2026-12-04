"""🧪 Verify extension build roots cannot be confused or replaced."""
import importlib.util
from pathlib import Path
import unittest

spec = importlib.util.spec_from_file_location("graph", Path(__file__).with_name("verify-locked-wasi-graph.py"))
graph = importlib.util.module_from_spec(spec)
spec.loader.exec_module(graph)

class ExtensionGraphTest(unittest.TestCase):
    def test_exact_component_roots(self):
        for name in ("wood", "concrete", "metal"):
            lane = "process-extension-" + name
            root = {"platform": "wasm32-wasip2", "mode": "build", "target": {"name": "semio_s_plugin_process_" + name + "_component", "kind": ["cdylib"]}, "dependencies": []}
            value = {"version": 1, "roots": [0], "units": [root]}
            self.assertEqual(graph.validate(value, lane), 1)
            root["target"]["name"] = "semio_s_plugin_process_robotic_component"
            with self.assertRaises(ValueError):
                graph.validate(value, lane)

    def test_activation_catalog_covers_acceptance_components(self):
        import json
        catalog = json.loads(Path(__file__).with_name("process-acceptance-components.json").read_text())
        self.assertEqual([(row["pluginId"], row["directoryName"]) for row in catalog], [("process", "🏭️process"), ("process-extension-robotic", "🤖️process-extension-robotic"), ("process-extension-wood", "🪓️process-extension-wood"), ("process-extension-concrete", "🏙️process-extension-concrete"), ("process-extension-metal", "🔩️process-extension-metal")])

if __name__ == "__main__":
    unittest.main()
