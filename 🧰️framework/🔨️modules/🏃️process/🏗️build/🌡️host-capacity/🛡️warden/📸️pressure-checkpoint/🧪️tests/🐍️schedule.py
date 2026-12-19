"""🗓️ Independent oracle of the pressure checkpoint schedule: a checkpoint is recorded when a calm host turns guarded or dangerous, and while the host stays guarded or dangerous when its level or trigger changes or a bucket (`PressureCheckpointPolicy.bucketMilliseconds` of the schema) passed since the last record. Exits 0 when every `record` of the fixture equals the rule.
@see ./🔣️schedule.json
@see ../../🧬️schema/🔣️.json"""
import json,sys

samples=json.load(open(sys.argv[1],encoding="utf-8"))["samples"]
bucket=json.load(open(sys.argv[2],encoding="utf-8"))["definitions"]["PressureCheckpointPolicy"]["const"]["bucketMilliseconds"]
level,trigger,last=None,None,-bucket
for index,row in enumerate(samples):
    calm=level in (None,"calm")
    record=int(row["level"]!="calm") if calm else int(row["level"]!=level or row["trigger"]!=trigger or row["offset"]-last>=bucket)
    if record!=row["record"]:
        sys.exit("sample %d: the rule records %d, the fixture %d" % (index,record,row["record"]))
    if record:last=row["offset"]
    level,trigger=row["level"],row["trigger"]
