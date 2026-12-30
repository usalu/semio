"""🧾 Independently check mixed-rate archive member, price and VAT records."""

from decimal import Decimal
from io import BytesIO
from pathlib import Path
from zipfile import ZipFile
import json

directory = Path(__file__).parent / "🗑️generated" / "swiss-mixed-check"
fixture = json.loads(Path("✏️s/🔌️plugins/📑️tender/🧪️tests/sia-reply-match.json").read_text())
offered = {Decimal(str(part["rate"])): int(part["signedCents"]) for part in fixture["parts"]}
for kind in ("browser", "native"):
    for stage in ("request", "offer"):
        with ZipFile(directory / f"{kind}-{stage}.sia.zip") as outer:
            assert outer.testzip() is None
            manifest = json.loads(outer.read("semio-sia-set.json"))
            assert manifest["version"] == 1
            assert len(manifest["parts"]) == len(offered)
            assert set(outer.namelist()) == {"semio-sia-set.json", *(part["name"] for part in manifest["parts"])}
            for part in manifest["parts"]:
                rate = Decimal(str(part["rate"]))
                with ZipFile(BytesIO(outer.read(part["name"]))) as inner:
                    assert inner.testzip() is None
                    records = inner.read("SIAFILE.e1s").decode().splitlines()
                positions = [record for record in records if record.startswith("G") and record[41] == "6"]
                assert len(positions) == 1
                vat = [int(record[74:81]) for record in records if record.startswith("C") and record[4:7] == "203"]
                assert vat == ([int(rate * 100)] if rate else [])
                record = positions[0]
                assert record[60] == ("A" if stage == "offer" else " ")
                assert int(record[61:74]) == (offered[rate] if stage == "offer" else 0)

print("Python verified ZIP names, CRCs, wire VAT and explicit signed unit prices in four sets.")
