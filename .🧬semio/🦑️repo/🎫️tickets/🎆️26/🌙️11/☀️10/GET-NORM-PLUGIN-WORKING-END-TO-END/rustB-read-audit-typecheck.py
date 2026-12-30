"""Type check of the patched compliance crate with its unit tests against the libraries of the build folder."""
import os,sys,shutil,subprocess,tomllib
T=sys.argv[1]; PATCH=sys.argv[2]; scratch=sys.argv[3]
source=open(T+"/norm-typecheck.py",encoding="utf-8").read().rstrip()
assert source.endswith("main()")
g={"__file__":T+"/norm-typecheck.py","__name__":"check"}
sys.argv=["norm-typecheck.py",scratch,"en1995"]
exec(compile(source[:-len("main()")],"norm-typecheck.py","exec"),g)
TREE,FROZEN=g["TREE"],g["FROZEN"]; PLUGIN="✏️s/🔌️plugins/📕️norm"
os.makedirs(g["OUT"])
shutil.copytree(os.path.join(FROZEN,PLUGIN,"⚖️compliance"),os.path.join(TREE,PLUGIN,"⚖️compliance"),symlinks=True)
ran=subprocess.run(["git","apply","--whitespace=nowarn",PATCH],cwd=TREE,env={**os.environ,"GIT_CEILING_DIRECTORIES":scratch},capture_output=True,text=True)
assert not ran.returncode,ran.stderr
for marker in ("📋️build-owners.json","📋️project.json","🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🔣️mutation-authority.json"): g["frozen"](marker)
g["follow"]([os.path.relpath(os.path.join(d,f),TREE) for d,_,fs in os.walk(TREE) for f in fs])
workspace=tomllib.load(open(os.path.join(FROZEN,PLUGIN,"Cargo.toml"),"rb"))["workspace"]
folder=os.path.join(TREE,PLUGIN,"⚖️compliance/📦️packages/🦀️rust")
crate=g["Crate"](folder,tomllib.load(open(folder+"/Cargo.toml","rb")),workspace,os.path.join(TREE,PLUGIN))
beside=os.path.join(TREE,PLUGIN,"⚖️compliance/🧪️tests/🥣️companion/📦️packages/🦀️rust")
companion=g["Crate"](beside,tomllib.load(open(beside+"/Cargo.toml","rb")),workspace,os.path.join(TREE,PLUGIN))
crates={crate.package:crate,companion.package:companion}; crate.switch({"compliance-testing","test-support"},crates)
libraries=g["Libraries"](); checker=g["Checker"](crates,libraries)
if checker.library(crate.package):
    checker.compile(crate,"test",crate.name,crate.root)
    for test,root in crate.tests: checker.compile(crate,"integration",test.replace("-","_"),root)
    checker.compile(companion,"test",companion.name,companion.root)
for reason,names in checker.unchecked.items(): print(f"NOT CHECKED, {reason}: {', '.join(names)}")
print(f"{len(checker.errors)} errors, {checker.targets} targets compiled; peak {checker.peak[0]} MB")
