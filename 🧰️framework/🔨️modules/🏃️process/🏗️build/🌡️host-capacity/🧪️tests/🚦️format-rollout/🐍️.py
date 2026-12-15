"""🚦 Independent oracle of the write format of a grant: the highest format the installed reader is known to read, never above the format of the source and never below the oldest supported one; a manifest that says nothing usable means the oldest supported format. Prints one write format per case as JSON."""
import json,os,sys
here=os.path.dirname(os.path.abspath(__file__))
vectors=json.load(open(os.path.join(here,"🔣️.json"),encoding="utf-8"))
oldest=vectors["oldest"]
def installed(manifest):
    if not isinstance(manifest,dict):return oldest
    value=manifest.get("grantFormat")
    if isinstance(value,bool) or not isinstance(value,int) or value<oldest:return oldest
    return value
json.dump([min(vectors["source"],installed(case["manifest"])) for case in vectors["cases"]],sys.stdout)
