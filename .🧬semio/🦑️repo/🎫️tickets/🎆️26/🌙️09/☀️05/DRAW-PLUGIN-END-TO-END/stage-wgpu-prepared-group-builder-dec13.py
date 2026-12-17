from pathlib import Path
import hashlib, json, re, zipfile
T=Path(__file__).parent
GUARDS=json.loads('{\n  "\\ud83e\\uddf0\\ufe0fframework/\\ud83d\\udd28\\ufe0fmodules/\\ud83d\\uddb1\\ufe0fui/\\ud83c\\udfaf\\ufe0ftargets/\\ud83e\\uddca\\ufe0fwgpu/\\ud83c\\udf9f\\ufe0fprepared/\\ud83e\\udd80\\ufe0f.rs": "4d3f7e388437e43cc4896a4e564fe93765fe95b29516c8658a8fa6df72d6bf32",\n  "\\ud83e\\uddf0\\ufe0fframework/\\ud83d\\udd28\\ufe0fmodules/\\ud83d\\uddb1\\ufe0fui/\\ud83c\\udfaf\\ufe0ftargets/\\ud83e\\uddca\\ufe0fwgpu/\\ud83c\\udf9f\\ufe0fprepared/\\ud83e\\uddeegroup-measure/\\ud83e\\udd80\\ufe0f.rs": null,\n  "\\ud83e\\uddf0\\ufe0fframework/\\ud83d\\udd28\\ufe0fmodules/\\ud83d\\uddb1\\ufe0fui/\\ud83c\\udfaf\\ufe0ftargets/\\ud83e\\uddca\\ufe0fwgpu/\\ud83c\\udf9f\\ufe0fprepared/\\ud83d\\udd27\\ufe0frender-job-state-and-close/\\ud83e\\udd80\\ufe0f.rs": "c0aa6b0dbaf80ba725f2c4c81ef69e801584d501faabada16a4110c5d893a256",\n  "\\ud83e\\uddf0\\ufe0fframework/\\ud83d\\udd28\\ufe0fmodules/\\ud83d\\uddb1\\ufe0fui/\\ud83c\\udfaf\\ufe0ftargets/\\ud83e\\uddca\\ufe0fwgpu/\\ud83c\\udf9f\\ufe0fprepared/\\ud83e\\uddfe\\ufe0frender-commands-and-packet/\\ud83e\\udd80\\ufe0f.rs": "bd9afeb8ab2a08ad718e21c8f1ae2d1fc39167d098106387beb64a74982df14c",\n  "\\ud83e\\uddf0\\ufe0fframework/\\ud83d\\udd28\\ufe0fmodules/\\ud83d\\uddb1\\ufe0fui/\\ud83c\\udfaf\\ufe0ftargets/\\ud83e\\uddca\\ufe0fwgpu/\\ud83c\\udf9f\\ufe0fprepared/\\ud83e\\uddea\\ufe0ftesting/\\ud83e\\udd80\\ufe0f.rs": "6a1bf12bcc68f54301bc4570a4a51908c31cc57a6959c88f58867d2cd40f99fe",\n  "\\ud83e\\uddf0\\ufe0fframework/\\ud83d\\udd28\\ufe0fmodules/\\ud83d\\uddb1\\ufe0fui/\\ud83c\\udfaf\\ufe0ftargets/\\ud83e\\uddca\\ufe0fwgpu/\\ud83c\\udf9f\\ufe0fprepared/\\ud83c\\udfc1\\ufe0fjob-completion-and-interactive-job/\\ud83e\\udd80\\ufe0f.rs": "000a5e47b257aaea563e598179569d21283e15f06cc07cb9b31caa5758fec548"\n}')
for name, expected in GUARDS.items():
 p=Path(name)
 actual=hashlib.sha256(p.read_bytes()).hexdigest() if p.exists() else None
 if actual != expected: raise RuntimeError(f"base changed: {name}")
lines=(T/'wgpu-prepared-group-builder-dec13.DRAFT.patch').read_text().splitlines(keepends=True)
i=0; changes={}
while i<len(lines):
 assert lines[i].startswith('--- '); old=lines[i][4:].strip(); i+=1
 assert lines[i].startswith('+++ b/'); name=lines[i][6:].strip(); i+=1
 source=[] if old=='/dev/null' else Path(name).read_text().splitlines(keepends=True)
 output=[]; cursor=0
 while i<len(lines) and lines[i].startswith('@@ '):
  match=re.match(r'@@ -(\d+)(?:,\d+)? \+(\d+)(?:,\d+)? @@',lines[i]); assert match
  start=int(match.group(1)); start=start-1 if start else 0
  assert cursor<=start; output.extend(source[cursor:start]); cursor=start; i+=1
  while i<len(lines) and not lines[i].startswith(('@@ ','--- ')):
   line=lines[i]; assert line[0] in ' +-'; content=line[1:]
   if line[0] in ' -': assert source[cursor]==content; cursor+=1
   if line[0] in ' +': output.append(content)
   i+=1
 output.extend(source[cursor:]); changes[name]=''.join(output)
assert set(changes)==set(GUARDS)
out=T/'🗑️generated';out.mkdir(exist_ok=True)
with zipfile.ZipFile(out/'wgpu-prepared-group-builder-dec13.zip','w',zipfile.ZIP_DEFLATED) as z:
 for name,content in changes.items(): z.writestr(name,content)
 z.writestr('stage-guards.json',json.dumps(GUARDS,indent=2))
print('staged',len(changes),'guarded files')
