"""🩹️ Independent oracle for the heal of a dangling dependency store link: what a link at a path that targets a path below the store generations ends as, derived from the path text and the existence of the target alone."""
import json,sys
def status(case):
    parts=[part for part in case["target"].replace("\\","/").split("/") if part]
    below=[i for i,part in enumerate(parts) if part=="j"]
    in_generation=bool(below) and below[-1]>0 and len(parts)-below[-1]-1>=2
    if not in_generation:
        return "foreign"
    return "healthy" if case["targetExists"] else "removed"
print(json.dumps([status(case) for case in json.load(open(sys.argv[1]))["cases"]]))
