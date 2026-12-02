import json,re,sys
policy,table,commands,classes=json.load(open(sys.argv[1])),json.load(open(sys.argv[2])),json.load(open(sys.argv[3])),json.load(open(sys.argv[4]))
patterns=[re.compile(p) for p in policy["releaseBuildPatterns"]]
def order(name):return table.get(name,max(table.values())+1)
def yields(lines,automation,build):
    if order(build)>=order(automation):return False
    return any(p.search(line.strip()) for line in lines for p in patterns)
print(json.dumps([yields(row,classes[0],classes[1]) for row in commands]))
