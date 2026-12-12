from pathlib import Path
import difflib, hashlib
root=Path.cwd(); ticket=Path(__file__).parent
base=Path('🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🛡️resilience')
live=(root/base/'🟦️.ts').read_text(); lost=(root/'.cache/f/lost/1796866611043-000000-g1-server'/base/'🟦️.ts').read_text(); schema=(root/base/'🧬️schema/🔣️.json').read_text(); test=(root/base/'🧪️tests/🟦️.ts').read_text(); python=(root/base/'🧪️tests/🐍️.py').read_text()
start=lost.index('/** ⏱️ The policy of the admission reads:'); end=lost.index('/** 🏭️ Creates a store guard.',start); block=lost[start:end]; marker='/** 🏭️ Creates a store guard.'
assert live.count(marker)==1 and 'createBoundedReadV1' not in live
newlive=live.replace(marker,block+marker)
assert '"StoreDeadlinePolicy"' not in schema and '"storeDeadlines"' not in schema
new_schema=schema.replace('  "CodeSnapshotPublicationPolicy": {','  "StoreDeadlinePolicy": {"const": {"baseMs": 10000, "factor": 2, "maxMs": 120000}},\n  "CodeSnapshotPublicationPolicy": {',1)
new_schema=new_schema.replace('    "publicationProgress"\n   ],','    "publicationProgress",\n    "storeDeadlines"\n   ],',1)
new_schema=new_schema.replace('    "publicationProgress": {','    "storeDeadlines": {"type":"array","items":{"type":"object","additionalProperties":false,"required":["name","overruns","deadlineMs"],"properties":{"name":{"type":"string"},"overruns":{"type":"integer","minimum":0},"deadlineMs":{"type":"integer","minimum":0}}}},\n    "publicationProgress": {',1)
assert new_schema.count('"storeDeadlines"')==2
newtest=test.replace('createStoreGuardV1,healthPathV1','createStoreGuardV1,storeDeadlineV1,healthPathV1',1)
needle='test("the restart jitter matches the fixture'
testblock='test("store read deadlines match the neutral fixture",()=>{\n for(const row of fixture.storeDeadlines)expect(storeDeadlineV1(row.overruns)).toBe(row.deadlineMs);\n});\n\n'
assert needle in newtest; newtest=newtest.replace(needle,testblock+needle,1)
needle='try:\n    import jsonschema'
assert needle in python
newpython=python.replace(needle,'for case in FIXTURE["storeDeadlines"]:\n    expected=min(120000,10000 * 2 ** min(case["overruns"],32))\n    check(expected==case["deadlineMs"],"store deadline "+case["name"])\n\n'+needle,1)
parts=[]
for path,old,new in [(str(base/'🟦️.ts'),live,newlive),(str(base/'🧬️schema/🔣️.json'),schema,new_schema),(str(base/'🧪️tests/🟦️.ts'),test,newtest),(str(base/'🧪️tests/🐍️.py'),python,newpython)]:
 parts.extend(difflib.unified_diff(old.splitlines(keepends=True),new.splitlines(keepends=True),fromfile='a/'+path,tofile='b/'+path))
patch=''.join(parts);(ticket/'resilience-bounded-read-recovery.patch').write_text(patch);print('patch sha256',hashlib.sha256(patch.encode()).hexdigest())
