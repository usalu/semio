from pathlib import Path
import resource
base=Path('🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🛡️resilience')
source=(base/'🧪️tests/🐍️.py').read_text(); needle='try:\n    import jsonschema'
assert source.count(needle)==1
injected='''for case in FIXTURE["storeDeadlines"]:\n    expected=min(120000,10000 * 2 ** min(case["overruns"],32))\n    check(expected==case["deadlineMs"],"store deadline "+case["name"])\n\nSCHEMA["definitions"]["StoreDeadlinePolicy"]={"const":{"baseMs":10000,"factor":2,"maxMs":120000}}\nf=SCHEMA["definitions"]["Fixture"]\nf["required"].append("storeDeadlines")\nf["properties"]["storeDeadlines"]={"type":"array","items":{"type":"object","additionalProperties":False,"required":["name","overruns","deadlineMs"],"properties":{"name":{"type":"string"},"overruns":{"type":"integer","minimum":0},"deadlineMs":{"type":"integer","minimum":0}}}}\n\n'''
source=source.replace(needle,injected+needle,1)
exec(compile(source,str(base/'🧪️tests/🐍️.py'),'exec'),{'__file__':str((base/'🧪️tests/🐍️.py').resolve()),'__name__':'__main__'})
print('python maxrss',resource.getrusage(resource.RUSAGE_SELF).ru_maxrss)
