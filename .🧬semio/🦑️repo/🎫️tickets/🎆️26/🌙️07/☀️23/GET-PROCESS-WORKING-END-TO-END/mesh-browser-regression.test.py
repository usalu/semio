#!/usr/bin/env python3
"""🧪 Verify imported mesh browser cases and their replay inputs."""
import json
from pathlib import Path
import struct
import unittest

ROOT = Path(__file__).resolve().parent


class MeshBrowserRegression(unittest.TestCase):
    def test_import_cases_replay_closed_mesh_and_assert_preview_volume(self):
        cases = json.loads((ROOT / "process-actions-machines-import.json").read_text())
        for fmt in ("obj", "stl"):
            for capability in ("cut", "drill"):
                prefix = f"I-mesh-{fmt}-{capability}"
                subset = [step for step in cases if step["name"].startswith(prefix)]
                selected = [step for step in subset if "files" in step]
                self.assertEqual(len(selected), 1, prefix)
                path = ROOT / selected[0]["files"]["paths"][0]
                self.assertEqual(path.suffix, "." + fmt)
                raw = path.read_bytes()
                if fmt == "obj":
                    lines = raw.decode().splitlines()
                    vertices = [tuple(map(float, s.split()[1:])) for s in lines if s.startswith("v ")]
                    faces = [tuple(int(i)-1 for i in s.split()[1:]) for s in lines if s.startswith("f ")]
                    triangles = [[vertices[i] for i in face] for face in faces]
                else:
                    count = struct.unpack_from("<I", raw, 80)[0]
                    self.assertEqual(len(raw), 84 + 50 * count)
                    triangles = [[struct.unpack_from("<3f", raw, 84 + i * 50 + 12 + j * 12) for j in range(3)] for i in range(count)]
                self.assertEqual(len(triangles), 12)
                edges = {}
                signed = 0.0
                for a, b, c in triangles:
                    for u, v in ((a, b), (b, c), (c, a)):
                        key = tuple(sorted((u, v)))
                        edges[key] = edges.get(key, 0) + 1
                    signed += (a[0]*(b[1]*c[2]-b[2]*c[1]) + a[1]*(b[2]*c[0]-b[0]*c[2]) + a[2]*(b[0]*c[1]-b[1]*c[0])) / 6
                self.assertTrue(all(n == 2 for n in edges.values()))
                self.assertAlmostEqual(abs(signed), 0.045*0.045*0.02, delta=1e-10)
                placement = next(s for s in subset if "adds one step" in s["name"])
                self.assertIn("Number.isFinite(b.vol)", placement["js"])
                self.assertIn("Number.isFinite(a.vol)", placement["js"])
                self.assertIn("a.vol<b.vol*(1-1e-5)", placement["js"])
                self.assertIn("!a.preview", placement["js"])


if __name__ == "__main__":
    unittest.main()
