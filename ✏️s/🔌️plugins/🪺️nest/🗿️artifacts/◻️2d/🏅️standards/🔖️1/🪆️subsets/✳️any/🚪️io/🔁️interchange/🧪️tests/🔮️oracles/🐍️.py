"""Reads the interchange goldens with Python's own csv, json and XML readers, which share no code with the exporters."""
import collections, csv, json, pathlib, unittest
import xml.etree.ElementTree as ElementTree

FIXTURES = pathlib.Path(__file__).resolve().parent.parent / "🧫️fixtures"
SVG = "{http://www.w3.org/2000/svg}"


def read(name):
    return (FIXTURES / name).read_text(encoding="utf-8")


def rows(name, delimiter=","):
    with (FIXTURES / name).open(encoding="utf-8", newline="") as file:
        return list(csv.DictReader(file, delimiter=delimiter))


class Goldens(unittest.TestCase):
    def setUp(self):
        self.report = json.loads(read("🏆️report.en.json"))
        self.quantities = {p["partId"]: p["quantity"] for p in self.report["parts"]}

    def test_part_list(self):
        parts = rows("🏆️parts.csv")
        self.assertEqual({r["id"]: int(r["quantity"]) for r in parts}, self.quantities)
        for row in parts:
            self.assertTrue(row["outline"].startswith("M ") and row["outline"].endswith(" Z"))

    def test_german_part_list(self):
        first = rows("📊️parts.csv", ";")[0]
        self.assertEqual((first["Bezeichnung"], first["Menge"], first["Höhe"]), ("Side, left", "2", "300,5"))

    def test_report_figures_are_consistent_in_both_languages(self):
        german = json.loads(read("🏆️report.de.json"))
        self.assertEqual(german["metrics"], self.report["metrics"])
        metrics = self.report["metrics"]
        self.assertEqual(metrics["placedCount"], sum(p["placed"] for p in self.report["parts"]))
        self.assertEqual(metrics["unplacedCount"], len(self.report["unplaced"]))
        sheet = self.report["sheets"][0]
        self.assertAlmostEqual(sheet["utilisation"], sheet["partAreaMm2"] / sheet["areaMm2"], places=5)

    def test_svg_page(self):
        root = ElementTree.fromstring(read("🏆️page.svg").encode("utf-8"))
        self.assertEqual(root.get("width"), "400mm")
        definitions = {n.get("data-nest-part"): int(n.get("data-quantity")) for n in root.iter() if n.get("data-nest-part")}
        self.assertEqual(definitions, self.quantities)
        instances = [n.get("data-nest-instance") for n in root.iter(SVG + "path") if n.get("data-nest-instance")]
        self.assertEqual(len(instances), len(set(instances)))
        self.assertEqual(collections.Counter(i.split("#")[0] for i in instances), self.quantities)

    def test_dxf_page_has_one_insert_per_copy(self):
        lines = read("🏆️page.dxf").split("\n")[:-1]
        pairs = list(zip(map(int, lines[::2]), lines[1::2]))
        inserts = collections.Counter(next(v for c, v in pairs[i + 1:] if c == 2) for i, pair in enumerate(pairs) if pair == (0, "INSERT"))
        self.assertEqual(inserts, self.quantities)
        self.assertEqual(pairs.count((0, "BLOCK")), pairs.count((0, "ENDBLK")))


if __name__ == "__main__":
    unittest.main()
