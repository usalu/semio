import hashlib, importlib.util, json, pathlib, tempfile, unittest
P = pathlib.Path(__file__).parent
spec = importlib.util.spec_from_file_location("audit", P / "lock-impact.py")
audit = importlib.util.module_from_spec(spec); spec.loader.exec_module(audit)
def lock(rows):
    return ("version = 4\n" + "".join("[[package]]\nname = " + json.dumps(n) + "\nversion = " + json.dumps(v) + "\nsource = " + json.dumps(s) + "\nchecksum = " + json.dumps(c) + "\ndependencies = " + json.dumps(d) + "\n" for n,v,s,c,d in rows)).encode()
class Test(unittest.TestCase):
    def test_vectors(self):
        for row in json.loads((P / "lock-impact-vectors.json").read_text()):
            self.assertEqual(audit.compare(lock(row["before"]), lock(row["after"]))["registryChanges"], row["changed"], row["name"])
    def test_local_identity_vector(self):
        vectors=json.loads((P / "lock-impact-vectors.json").read_text())
        row=next(x for x in vectors if x["name"] == "local-added")
        result=audit.compare(lock(row["before"]),lock(row["after"]))
        self.assertEqual(result["localAdded"],row["localAdded"])
    def test_deduplicates_workspace_counts(self):
        with tempfile.TemporaryDirectory() as d:
            root=pathlib.Path(d); (root/"objects").mkdir(); value=lock([["local-widget","1.0.0","path","",[]]]); sha=hashlib.sha256(value).hexdigest(); (root/"objects"/sha).write_bytes(value)
            desc={"version":1,"bases":{"a/Cargo.lock":None,"b/Cargo.lock":None},"objects":{"a/Cargo.lock":sha,"b/Cargo.lock":sha},"deletes":[]}
            (root/"stage.json").write_text(json.dumps(desc)); result=audit.audit(root/"stage.json")
            self.assertEqual(result["localAddedUnique"],1); self.assertEqual(result["localAddedSample"][0]["workspaces"],2)
    def test_multiple_receipts(self):
        with tempfile.TemporaryDirectory() as d:
            root=pathlib.Path(d); value=lock([["local-widget","1.0.0","path","",[]]]); sha=hashlib.sha256(value).hexdigest(); stages=[]
            for i in range(2):
                part=root/str(i); (part/"objects").mkdir(parents=True); (part/"objects"/sha).write_bytes(value)
                desc={"version":1,"id":"slice-"+str(i),"bases":{f"{i}/Cargo.lock":None},"objects":{f"{i}/Cargo.lock":sha},"deletes":[]}
                path=part/"stage.json"; path.write_text(json.dumps(desc)); stages.append(path)
            result=audit.audit_many(stages); self.assertEqual(result["paths"],2); self.assertEqual(len(result["receipts"]),2); self.assertEqual(result["localAddedSample"][0]["workspaces"],2)
            self.assertRaises(ValueError,audit.audit_many,[stages[0],stages[0]])
            desc["id"]="slice-0"; stages[1].write_text(json.dumps(desc)); self.assertRaises(ValueError,audit.audit_many,stages)
            desc["id"]="slice-1"; desc["bases"]={"0/Cargo.lock":None}; desc["objects"]={"0/Cargo.lock":sha}; stages[1].write_text(json.dumps(desc)); self.assertRaises(ValueError,audit.audit_many,stages)
    def test_custody_and_paths(self):
        with tempfile.TemporaryDirectory() as d:
            root=pathlib.Path(d); (root/"base").mkdir(); (root/"objects").mkdir(); before=lock([["a","1","registry+x","abc",[]]]); after=lock([["a","2","registry+x","def",[]]])
            sha=lambda x: hashlib.sha256(x).hexdigest(); (root/"base"/sha(before)).write_bytes(before); (root/"objects"/sha(after)).write_bytes(after)
            desc={"version":1,"bases":{"a/Cargo.lock":sha(before)},"objects":{"a/Cargo.lock":sha(after)},"deletes":[]}
            (root/"stage.json").write_text(json.dumps(desc)); self.assertEqual(audit.audit(root/"stage.json")["paths"],1); self.assertEqual(audit.audit(root/"stage.json")["receiptSha256"],sha((root/"stage.json").read_bytes()))
            (root/"objects"/sha(after)).write_bytes(b"tampered"); self.assertRaises(ValueError,audit.audit,root/"stage.json")
            desc["objects"]={"../Cargo.lock":sha(after)}; (root/"stage.json").write_text(json.dumps(desc)); self.assertRaises(ValueError,audit.audit,root/"stage.json")
if __name__ == "__main__": unittest.main()
