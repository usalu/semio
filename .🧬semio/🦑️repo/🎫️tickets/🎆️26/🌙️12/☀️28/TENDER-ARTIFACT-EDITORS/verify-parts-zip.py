from pathlib import Path
import os,json,zipfile
folder=Path(os.environ["T"])/"🗑️generated"
manifest="semio-sia-replies.json"
with zipfile.ZipFile(folder/"out.bid.zip") as original, zipfile.ZipFile(folder/"python.bid.zip","w",compression=zipfile.ZIP_DEFLATED) as independent:
    assert original.testzip() is None
    data=json.loads(original.read(manifest))
    assert data["bidder"]=="Andermatt" and len(data["parts"])==3
    for part in reversed(data["parts"]):
        rate,name=part["rate"],part["name"]
        member=f"vat-{rate:.2f}/{name}"
        supplied=(folder/f"{rate}-{name}").read_bytes()
        assert supplied==original.read(member)
        independent.writestr(member,supplied)
    independent.writestr(manifest,json.dumps(data,ensure_ascii=False,indent=2))
    print("Python checked every original",len(original.namelist()))
