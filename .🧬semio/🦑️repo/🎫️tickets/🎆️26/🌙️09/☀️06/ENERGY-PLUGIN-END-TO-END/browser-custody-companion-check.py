"""🔎 Check captured custody companion interfaces against current renderer consumers."""
import base64,json
from pathlib import Path
R=Path(".cache/f/runs")
def rows(run):
 text=(R/run/"output.log").read_text()
 result=next(json.loads(line)["result"]["rows"] for line in text.splitlines() if line.startswith("{"))
 return {row["path"]:base64.b64decode(row["base64"]).decode() for row in result if "base64" in row}
def pick(data,part):
 return next(value for path,value in data.items() if part in path)
root=rows("20261230T022735316Z-79557-eo9sb9"); schema=rows("20261230T022801924Z-83127-pb5n62");m06=rows("20261230T023017403Z-2443-lb4d31");server=rows("20261230T023021552Z-2916-6xty3g")
r=pick(root,"browser-store/🟦️.ts");a=pick(m06,"📚️library/");b=pick(server,"📚️library/");images=pick(m06,"🫧️images/");defs=json.loads(pick(schema,"🧬️schema/"))["definitions"]
assert "thumbnail(id:string):Promise<BrowserThumbnailV1|null>" in r
assert "thumbnail(id:string):Promise<Uint8Array|null>" in a and "thumbnail:id=>store.thumbnail(id)" in a
assert "open(file:Uint8Array,guest:BrowserImportGuestV1)" in a and "open(file:Uint8Array,signal?:AbortSignal)" in b
assert "reserveCustody" in a and "recoverBrowserCustodyV1" in a and "browserCustodyHolderV1" in images and "withTemporaryBrowserImagesV1" in images
assert "BackupImageReads" not in defs and "ContainerLength" not in defs
assert "export const browserBlobHolderV1" not in a
base=Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary")
ui=(base/"🟦️.tsx").read_text();shell=(base/"🪝️shell/🟦️.tsx").read_text()
assert "library.open(picked.bytes, signal)" in ui and "picture.bytes" in ui
assert "browserBlobHolderV1" in shell and "library.open((await presentFile(locale)).bytes)" in shell
print("PASS captured companion evidence: custody lifecycle present; thumbnail, guest API, schema and live callers need reconciliation")
