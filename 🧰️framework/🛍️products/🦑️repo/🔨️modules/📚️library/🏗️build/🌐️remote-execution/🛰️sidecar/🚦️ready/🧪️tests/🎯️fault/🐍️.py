import json,os,re,unittest
here=os.path.dirname(__file__)
policy=json.load(open(os.path.join(here,"..","..","🧬️schema","🔣️.json"),encoding="utf8"))
cases=json.load(open(os.path.join(here,"🔣️.json"),encoding="utf8"))["cases"]
def find(obj,key):
    if isinstance(obj,dict):
        if key in obj:return obj[key]
        for v in obj.values():
            r=find(v,key)
            if r is not None:return r
patterns=find(policy,"faultPatterns")
def fault(lines):
    for source in patterns:
        expression=re.compile(source)
        for line in lines:
            if expression.search(line):return line[:4000]
    return None
class Fault(unittest.TestCase):
    def test_cases(self):
        for case in cases:
            self.assertEqual(fault(case["lines"]),case["fault"],case["name"])
if __name__=="__main__":unittest.main()
