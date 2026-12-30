"""🧮 Verify the Swiss exchange archive inventory, fixed-width prices and VAT independently."""

from collections import defaultdict
from decimal import Decimal as D, ROUND_HALF_UP
from io import BytesIO
from pathlib import Path
from zipfile import ZipFile
import json
import sys


plugin = Path("✏️s/🔌️plugins/📑️tender")
scratch = Path(__file__).parent / "🗑️generated"
single = json.loads((plugin / "🧪️tests/sia-bid.json").read_bytes(), parse_float=D)
mixed = json.loads((plugin / "🧪️tests/sia-set-bid.json").read_bytes(), parse_float=D)
source = json.loads((plugin / "🗿️artifacts/🧪️exchange/sia-basic.expected.json").read_bytes(), parse_float=D)
reply = json.loads((plugin / "🧪️tests/sia-reply-comparison.json").read_bytes(), parse_float=D)
mixed_doc = mixed["base"]
crbx_records = "SIAFILE.e1s"


def records(data):
    try:
        text = data.decode("utf-8-sig")
    except UnicodeDecodeError:
        text = data.decode("cp1252")
    lines = text.splitlines()
    assert lines[0].startswith("A") and lines[-1].startswith("Z")
    assert int(lines[-1][45:58]) == len(lines)
    return lines


def check_stream(data, base, price_map, rate, offered, legacy=False, mapped=False):
    lines = records(data)
    header = lines[0]
    assert header[7:15] == ("451-92  " if legacy else "CRBX1721")
    assert header[81:92].strip() == base["number"]
    assert header[92:122].strip() == base["title"]
    rates = [D(line[74:81]) / 100 for line in lines if line.startswith("C001203")]
    assert rates == ([rate] if rate else [])
    amounts = [line.ljust(74) for line in lines if line.startswith("G") and line[41:42] == "6"]
    assert len(amounts) == len(price_map)
    values = []
    for line, (code, quantity, price) in zip(amounts, price_map):
        assert line[43] == "A"
        assert D(line[44:58]) / 1000 == quantity
        if not mapped:
            assert f"{line[1:4]}.{line[7:10]}.{line[10:13]}" == code
        if offered:
            assert line[60] == "A"
            assert D(line[61:74]) / 100 == price
        else:
            assert line[60] == " " and D(line[61:74].strip() or "0") == 0
        values.append((rate, quantity, price))
    return values


def crbx(data):
    with ZipFile(BytesIO(data)) as archive:
        assert archive.testzip() is None
        assert archive.namelist().count(crbx_records) == 1
        return archive.read(crbx_records)


def joined(values, expected):
    def rounded(value):
        return int(value.quantize(D("1"), rounding=ROUND_HALF_UP))

    per_rate = defaultdict(int)
    for rate, quantity, price in values:
        per_rate[rate] += rounded(quantity * price * 100)
    net = sum(per_rate.values())
    vat = sum(rounded(net_cents * D(rate) / 100) for rate, net_cents in per_rate.items())
    assert {"net": net, "tax": vat, "gross": net + vat} == expected


def check_pair(folder, ext):
    rates = single["rates"]
    prices = [
        (r["code"], r["quantity"], single["prices"][r["code"]])
        for r in source["items"] if r["kind"] == "item"
    ]
    for stem, rate in [("invite", rates["source"]), ("submit", rates["offer"])]:
        data = (folder / f"{stem}.{ext}").read_bytes()
        if ext == "crbx":
            data = crbx(data)
        offered = stem == "submit"
        if not offered and folder.name == "edited":
            rate = rates["offer"]
        values = check_stream(data, source, prices, rate, offered, ext == "01s")
        if offered:
            joined(values, single["cents"])


def mixed_group(rate):
    return [
        (row["code"], row["quantity"], mixed["prices"][row["id"]])
        for row in mixed_doc["items"]
        if row["kind"] == "item" and row.get("tax", mixed_doc["tax"]) == rate
    ]


def check_set(folder, stem):
    offered = stem == "submit"
    with ZipFile(folder / f"{stem}.sia.zip") as files:
        assert files.testzip() is None
        manifest_name = "semio-sia-set.json"
        parts = [{"name": part["name"], "rate": part["rate"]} for part in mixed["parts"]]
        assert set(files.namelist()) == {manifest_name, *(part["name"] for part in parts)}
        assert len(files.namelist()) == len(parts) + 1
        manifest = json.loads(files.read(manifest_name), parse_float=D)
        target = {**mixed_doc, "items": [
            {**row, "price": mixed["prices"][row["id"]] if offered and row["kind"] == "item" else 0}
            for row in mixed_doc["items"]
        ]}
        assert manifest == {"version": 1, "document": target, "parts": parts}
        values = []
        for part in parts:
            rate = part["rate"]
            values.extend(check_stream(crbx(files.read(part["name"])), mixed_doc, mixed_group(rate), rate, offered, mapped=True))
        if offered:
            joined(values, mixed["cents"])


def check_replies(folder):
    with ZipFile(folder / "submit.bid.zip") as files:
        assert files.testzip() is None
        manifest_name = "semio-sia-replies.json"
        assert len(reply["members"]) == len(reply["rates"])
        parts = [{"name": name, "rate": rate} for name, rate in zip(reply["members"], reply["rates"])]
        manifest = json.loads(files.read(manifest_name), parse_float=D)
        assert manifest == {"version": 1, "bidder": reply["bidder"], "parts": parts}
        names = [f"vat-{part['rate']:.2f}/{part['name']}" for part in parts]
        assert set(files.namelist()) == {manifest_name, *names}
        assert len(files.namelist()) == len(parts) + 1
        values = []
        for name, part in zip(names, parts):
            data = files.read(name)
            if name.endswith(".crbx"):
                data = crbx(data)
            rate = D(part["rate"])
            values.extend(check_stream(data, mixed_doc, mixed_group(rate), rate, True, mapped=True))
        joined(values, mixed["cents"])


if sys.argv[1:] not in (["swiss-browser"], ["edited"]):
    raise SystemExit("Specify swiss-browser or edited")
folder = scratch / sys.argv[1]
for extension in ("e1s", "crbx"):
    check_pair(folder, extension)
for stem in ("invite", "submit"):
    check_set(folder, stem)
if folder.name == "swiss-browser":
    check_pair(folder, "01s")
    check_replies(folder)
print(f"Verified {folder.name} fixed-width prices, explicit zeroes, VAT and archive inventory")

