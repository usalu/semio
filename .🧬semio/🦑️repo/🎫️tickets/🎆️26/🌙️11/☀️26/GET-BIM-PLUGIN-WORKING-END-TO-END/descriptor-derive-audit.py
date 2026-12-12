from pathlib import Path
import json,re,tomllib,subprocess

root=Path('/Users/ueli/.lv/o/3f08/c/1ace066bbeda')
log=Path('.cache/f/runs/20261210T022716802Z-90474-uqbamk/output.log').read_text()
packages=set(re.findall(r'packageName\\":\\"([^\\]+)',log))
paths=subprocess.check_output(['rg','--files','-g','Cargo.toml'],cwd=root,text=True).splitlines()
dirs=[]
for path in paths:
 try:
  obj=tomllib.loads((root/path).read_text()); name=obj.get('package',{}).get('name')
  if name not in packages: continue
  source=obj.get('lib',{}).get('path','src/lib.rs')
  file=(root/path).parent/source
  if file.exists(): dirs.append((name,file.resolve().parent))
 except (OSError,ValueError,tomllib.TOMLDecodeError): continue
attrs=re.compile(r'((?:\s*#\[(?:[^\[\]]|\[[^\[\]]*\])*\]\s*)+)(?:pub(?:\([^)]*\))?\s+)?(?:struct|enum)\s+(\w+)',re.S)
keys=['deny_unknown_fields','default','transparent','tag','content','rename_all_fields','rename_all']
def policy(block,attr,key):
 value=None
 for m in re.finditer(r'#\['+attr+r'\((.*?)\)\]',block,re.S):
  x=re.search(r'(?<![\w])'+key+r'(?![\w])(?:\s*=\s*"([^"]*)")?',m.group(1))
  if x:value=x.group(1) if x.group(1) is not None else 'true'
 return value
seen=set();hits=[]
dirs.append(('framework-broad',root/'🧰️framework'))
for package,directory in dirs:
 for file in directory.rglob('*.rs'):
  if file in seen:continue
  seen.add(file)
  try:source=file.read_text()
  except (OSError,UnicodeError):continue
  for match in attrs.finditer(source):
   block,name=match.groups()
   derives=' '.join(re.findall(r'#\[derive\((.*?)\)\]',block,re.S))
   if not re.search(r'\b(?:RetireOwned|RetainedClone|NativeReceive|FromValue|ToValue|CanonicalJsonTree|RetainedEquality|RetainedProjection)\b',derives):continue
   if not re.search(r'#\[serde\(',block):continue
   differences=[f'{key}:{policy(block,"serde",key)}→{policy(block,"value",key)}' for key in keys if policy(block,'serde',key)!=policy(block,'value',key)]
   if differences:hits.append((package,str(file.relative_to(root)),name,','.join(differences)))
print('packages',len(packages),'entry_directories',len(dirs),'files',len(seen),'candidates',len(hits))
for row in hits:print('\t'.join(row))
