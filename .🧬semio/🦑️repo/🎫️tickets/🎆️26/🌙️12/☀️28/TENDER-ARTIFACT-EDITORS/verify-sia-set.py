from decimal import Decimal as D, ROUND_HALF_UP
from io import BytesIO
from pathlib import Path
from zipfile import ZipFile, ZIP_DEFLATED
import json

root = Path(__file__).parent / "🗑️generated"
fixture = json.loads(Path("🧪️tests/position-vat.json").read_text())
expected = {rate: (net,vat,gross) for rate,net,vat,gross in fixture["allocations"]}
def cents(value):
    return int((value*100).quantize(D("1"), rounding=ROUND_HALF_UP))
with ZipFile(root / "mixed.sia.zip") as outer, ZipFile(root / "revised.sia.zip","w",ZIP_DEFLATED) as revised:
    assert not outer.testzip()
    manifest = json.loads(outer.read("semio-sia-set.json"))
    revised.writestr("semio-sia-set.json", outer.read("semio-sia-set.json"))
    assert [part["rate"] for part in manifest["parts"]] == sorted(expected)
    for part in manifest["parts"]:
        name = part["name"]
        amount = outer.read(name)
        with ZipFile(BytesIO(amount)) as package:
            assert not package.testzip()
            records = package.read("SIAFILE.e1s").decode().splitlines()
            rates = [D(line[74:81])/100 for line in records if line.startswith("C001203")]
            rate = rates[0] if rates else D(0)
            assert rate == part["rate"] and len(rates) <= 1
            rows = [(i,line) for i,line in enumerate(records) if line.startswith("G") and line[41]=="6"]
            net = sum(cents(D(line[44:58])*D(line[61:74])/100000) for i,line in rows)
            vat = cents(D(net)*rate/10000)
            assert expected[rate] == (net,vat,net+vat)
            print(name,len(rows),net,vat,net+vat)
            if rate == 5:
                i,line = rows[0]
                records[i] = line[:60] + "A+000000002000" + line[74:]
                out = BytesIO()
                with ZipFile(out,"w",ZIP_DEFLATED) as package2:
                    package2.comment = package.comment
                    package2.writestr("SIAFILE.e1s","\r\n".join(records)+"\r\n")
                amount = out.getvalue()
        revised.writestr(name,amount)
