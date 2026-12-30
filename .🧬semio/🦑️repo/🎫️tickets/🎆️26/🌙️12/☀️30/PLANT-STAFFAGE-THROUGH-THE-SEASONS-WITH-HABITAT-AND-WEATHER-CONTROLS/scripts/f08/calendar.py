"""📅️ calendar.py <asset>: the stages of a plant's habitat calendar with their English descriptions."""
import json, sys
h = json.load(open(f"/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🌳️vegetation/{sys.argv[1]}/🌱️habitat/🔣️.json"))["habitat"]
print({k: v for k, v in h.items() if k in ("authored", "species")})
for s in h["calendar"]:
    print(f"- {s['id']} | {s['title']['en']} | {s['description']['en']}")
