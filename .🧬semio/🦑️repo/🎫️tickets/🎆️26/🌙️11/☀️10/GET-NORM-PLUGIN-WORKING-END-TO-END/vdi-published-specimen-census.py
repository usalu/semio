import collections,csv,hashlib,io,pathlib,urllib.request,zipfile,sys
symbols={"p29_laengenausdehnung","p29_lifetime","p29_maxbetriebstemperatur","p29_maxbetriebsdruck"}
def inspect_archive(url):
 with urllib.request.urlopen(url,timeout=12) as response:
  raw=response.read(12_000_001)
 if len(raw)>12_000_000: raise ValueError(f"Archive exceeds witness bound: {url}")
 print("\nArchive",hashlib.sha256(raw).hexdigest(),len(raw))
 with zipfile.ZipFile(io.BytesIO(raw)) as archive:
  for member in archive.infolist():
   if pathlib.PurePath(member.filename).suffix.lower()!=".vdi":continue
   if member.file_size>15_000_000: raise ValueError(f"Text exceeds witness bound: {member.filename}")
   data=archive.read(member)
   print("Member",member.filename,hashlib.sha256(data).hexdigest(),len(data))
   try:
    content=data.decode("utf-8-sig")
    print("UTF-8 yes")
   except UnicodeDecodeError:
    content=data.decode("iso-8859-1")
    print("UTF-8 no; one-byte decoding for structural counts")
   tags=collections.Counter()
   counts=collections.Counter()
   for fields in csv.reader(io.StringIO(content),delimiter=";"):
    if not fields: continue
    record=fields[0].strip()
    if record=="010": print("Header start",fields[:3])
    if record in {"600","610","800","810","820","830"}:counts[(record,len(fields))]+=1
    if record.replace(".","").isdigit():tags[record]+=1
   exact=[symbol for symbol in sorted(symbols) if symbol.encode("ascii") in data.lower()]
   print("Records",sum(tags.values()),"unique tags",len(tags),"selected record widths",sorted(counts.items()))
   print("Published function identifiers found:",exact)
for url in sys.argv[1:]:
 inspect_archive(url)
