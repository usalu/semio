import json,os,sys

def classify(path,own):
    if os.path.islink(path):
        return "link-own-generation" if os.path.realpath(path)==os.path.realpath(own) else "link-live-generation"
    return "directory" if os.path.isdir(path) else "absent"

print(json.dumps(classify(sys.argv[1],sys.argv[2])))
