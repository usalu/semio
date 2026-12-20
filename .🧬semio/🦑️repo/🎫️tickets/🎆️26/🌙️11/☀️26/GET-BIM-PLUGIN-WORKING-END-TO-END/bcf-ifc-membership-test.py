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
vectors_path = root / "bcf-ifc-membership-vectors.json"
vectors = json.loads(vectors_path.read_text())
cases = vectors["cases"]
case_guids = {row["id"]: row["guid"] for row in cases}
retirement = vectors["retirement"]
with tempfile.TemporaryDirectory(dir=root / "🗑️generated") as temporary:
    path = Path(temporary)
    for schema in ("IFC2X3", "IFC4"):
        model = ifcopenshell.file(schema=schema)
        for row in cases:
            model.create_entity(row["type"], GlobalId=row["guid"])
        model.write(str(path / "model.ifc"))
        def write_bcf(guids, exceptions=()):
            with zipfile.ZipFile(path / "model.bcfzip", "w") as archive:
                selection = "".join(f'<Component IfcGuid="{guid}"/>' for guid in guids)
                isolation = "".join(f'<Component IfcGuid="{guid}"/>' for guid in exceptions)
                archive.writestr("view.bcfv", f'<VisualizationInfo xmlns="urn:test"><Components><Selection>{selection}</Selection><Visibility DefaultVisibility="false"><Exceptions>{isolation}</Exceptions></Visibility></Components></VisualizationInfo>')
        write_bcf([row["guid"] for row in cases])
        assert oracle.check(path / "model.ifc", path / "model.bcfzip", root / "bcf-ifc-membership-vectors.json") == len(cases)
        write_bcf(["0000000000000000000005"])
        try:
            oracle.check(path / "model.ifc", path / "model.bcfzip", root / "bcf-ifc-membership-vectors.json")
        except AssertionError:
            pass
        else:
            raise AssertionError(f"{schema}: unmatched GUID accepted")
        model.remove(model.by_guid(case_guids[retirement["deleted"]]))
        model.write(str(path / "model.ifc"))
        selection = [case_guids[case] for case in retirement["remainingSelection"]]
        isolation = [case_guids[case] for case in retirement["remainingIsolation"]]
        write_bcf(selection, isolation)
        assert oracle.check(path / "model.ifc", path / "model.bcfzip") == len(selection) + len(isolation)
        print(f"{schema}: valid selection accepted; unmatched GUID rejected; live references accepted after retirement")
