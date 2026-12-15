import json,sys
from jsonschema import Draft7Validator
document=json.load(open(sys.argv[1],encoding="utf8"))
definitions=document["definitions"]
validator=Draft7Validator({"$ref":"#/definitions/Class","definitions":definitions})
classes=definitions["Classes"]["const"];roles=definitions["Roles"]["const"]
problems=[]
for name,value in classes.items():
    problems+=[name+": "+error.message for error in validator.iter_errors(value)]
problems+=["role "+role+" names no class" for role,name in roles.items() if name not in classes]
build=classes[roles["build"]]
plan={"darwin":[["set",build["nice"]],["run","taskpolicy","-b","-p"]] if build["darwin"]["processType"]=="Background" else [["set",build["nice"]]],
      "linux":[["set",build["nice"]],["run","ionice","-c",3 if build["linux"]["ioSchedulingClass"]=="idle" else 2,"-p"]],
      "win32":[["set",build["nice"]]]}
print(json.dumps({"problems":problems,"role":roles["build"],"nice":build["nice"],"plan":plan}))
