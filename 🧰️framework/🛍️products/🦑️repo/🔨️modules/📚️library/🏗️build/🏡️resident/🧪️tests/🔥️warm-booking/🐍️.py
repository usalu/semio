"""🔥️ Independent oracle of the warm booking: a scope whose cold peak is known has finished a load and left a warm memo; it books the measured warm peak when there is one, else the cold peak; a scope without a cold peak is cold and books nothing measured."""
import json,sys
out=[]
for row in json.load(sys.stdin):
    warm=row["cold"]>0
    out.append([warm,row["warm"] if warm and row["warm"]>0 else row["cold"]])
print(json.dumps(out))
