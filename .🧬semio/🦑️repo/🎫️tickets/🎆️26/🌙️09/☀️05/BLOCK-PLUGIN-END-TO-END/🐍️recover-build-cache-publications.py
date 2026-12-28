from pathlib import Path
import hashlib,json,os,shutil,stat,subprocess,sys
root=Path.home()/'.l/3f08/x/p-16c1dec9/m'
archives=Path(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/BLOCK-PLUGIN-END-TO-END")/'🗑️generated/cache-recovery'
prefix='🧰️framework/🛍️products/'
cli=prefix+'🦑️repo/🔨️modules/⌨️cli/📦️packages/🦀️rust/Cargo.toml'
plugins=prefix+'💻️os/🔨️modules/🔌️plugin/'
describe=plugins+'🖨️describe/📦️packages/🦀️rust/Cargo.toml'
records={
 'ec23b9fe412d34df0b4f/release':(cli,['repo','repo-dispatch']),
 '995599c1cba57b884e39/release':(cli,['repo','repo-dispatch']),
 '88595ba29d076f792d5e/prototype':(plugins+'🌐️browser-bundle/🏗️materialization/🦀️native-transpile/Cargo.toml',['semio-native-transpile']),
 '0011196291ae16176ffe/prototype':(describe,['semio-plugin-describe']),
 'b0d5ee87a3936de67bb2/prototype':(describe,['semio-plugin-describe']),
 '632a4c57d2304c4d2912/prototype':('🧰️framework/🔨️modules/🖼️canvas/🔤️fonts/📦️packages/🦀️rust/Cargo.toml',['pack-typst-font-assets']),
}
def identity(p):
 s=p.lstat()
 assert stat.S_ISREG(s.st_mode) and s.st_nlink==1 and s.st_mtime<1798243200,(p,s)
 result=subprocess.run(['/usr/sbin/lsof','-Fn',str(p)],capture_output=True,check=False)
 assert result.returncode==1 and not result.stdout,(p,result.returncode,result.stdout,result.stderr)
 return (s.st_dev,s.st_ino,s.st_size,s.st_ctime_ns,s.st_mtime_ns)
def digest(p):
 with p.open('rb') as f: return hashlib.file_digest(f,'sha256').hexdigest()
for k in sys.argv[1:]:
 owner,files=records[k]
 names=['.semio-artifact.json',*files]
 src=root/'published'/k
 dst=archives/('publication-'+k.replace('/','-'))
 assert src.resolve()==src and stat.S_ISDIR(src.lstat().st_mode)
 assert src.stat().st_dev!=archives.stat().st_dev
 assert sorted(p.name for p in src.iterdir())==names
 receipt=json.loads((src/names[0]).read_text())
 assert receipt['owner']==owner and sorted(receipt['files'])==files
 before={n:identity(src/n) for n in names}
 stage=dst.with_name(dst.name+'.stage')
 stage.mkdir()
 for n in names:
  shutil.copy2(src/n,stage/n)
  assert digest(src/n)==digest(stage/n),n
 assert {n:identity(src/n) for n in names}==before
 stage.rename(dst)
 detached=src.with_name('.'+src.name+'-block-headroom-'+str(os.getpid()))
 free=shutil.disk_usage(root).free
 src.rename(detached)
 shutil.rmtree(detached)
 print('Cache archived and retired:',k,free,shutil.disk_usage(root).free,flush=True)
