from pathlib import Path
import hashlib,zipfile,zlib
archive=Path(__file__).parent/'🗑️generated'/'layout_zip_actual.zip'
original=b'hello';name='assets/'+hashlib.sha256(original).hexdigest()
with zipfile.ZipFile(archive) as z:
 assert z.testzip() is None
 assert z.namelist()==['document.json','preflight-report.json','package-manifest.json',name]
 assert [z.read(n) for n in z.namelist()]==[b'{}',b'[]',b'{}',original]
 assert z.getinfo(name).CRC==zlib.crc32(original)
print('Python zipfile validated actual four-member archive, SHA-256 name and CRC')
