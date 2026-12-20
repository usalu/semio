import importlib.util
import json
from pathlib import Path
import tempfile
import zipfile
import ifcopenshell

root = Path(__file__).parent
spec = importlib.util.spec_from_file_location("oracle", root / "bcf-ifc-membership-oracle.py")
oracle = importlib.util.module_from_spec(spec)
spec.loader.exec_module(oracle)
cases = json.loads((root / "bcf-ifc-membership-vectors.json").read_text())["cases"]
with tempfile.TemporaryDirectory(dir=root / "🗑️generated") as temporary:
    path = Path(temporary)
    for schema in ("IFC2X3", "IFC4"):
        model = ifcopenshell.file(schema=schema)
        for row in cases:
            model.create_entity(row["type"], GlobalId=row["guid"])
        model.write(str(path / "model.ifc"))
        def write_bcf(guids):
            with zipfile.ZipFile(path / "model.bcfzip", "w") as archive:
                components = "".join(f'<Component IfcGuid="{guid}"/>' for guid in guids)
                archive.writestr("view.bcfv", f'<VisualizationInfo xmlns="urn:test"><Components><Selection>{components}</Selection></Components></VisualizationInfo>')
        write_bcf([row["guid"] for row in cases])
        assert oracle.check(path / "model.ifc", path / "model.bcfzip", root / "bcf-ifc-membership-vectors.json") == len(cases)
        write_bcf(["0000000000000000000005"])
        try:
            oracle.check(path / "model.ifc", path / "model.bcfzip", root / "bcf-ifc-membership-vectors.json")
        except AssertionError:
            pass
        else:
            raise AssertionError(f"{schema}: unmatched GUID accepted")
        print(f"{schema}: valid selection accepted; unmatched GUID rejected")
