"""🧪 Exercise pinned snapshot inventory against independent language-neutral vectors."""
import importlib.util
import json
import os
import tempfile
import unittest
from pathlib import Path

ticket=Path(__file__).parent
spec=importlib.util.spec_from_file_location('snapshot_conformance',ticket/'snapshot-conformance.py')
audit=importlib.util.module_from_spec(spec);spec.loader.exec_module(audit)
vectors=json.loads((ticket/'snapshot-conformance.vectors.json').read_text())
generated=ticket/'🗑️generated';generated.mkdir(exist_ok=True)
class SnapshotConformance(unittest.TestCase):
    def setUp(self):
        self.tmp=tempfile.TemporaryDirectory(prefix='sc-',dir=generated);self.root=Path(self.tmp.name);self.snapshot=self.root/'held';self.snapshot.mkdir();self.stage=self.root/'stage';(self.stage/'objects').mkdir(parents=True)
        self.descriptor={'version':1,'id':'one','bases':{},'objects':{},'deletes':[vectors['deleted']]}
        self.descriptor['bases'][vectors['deleted']]=vectors['base']
        for row in vectors['files']:
            path=self.snapshot/row['path'];path.parent.mkdir(parents=True,exist_ok=True);path.write_text(row['text'])
            self.assertEqual(audit.digest(path.read_bytes()),row['sha256'])
            (self.stage/'objects'/row['sha256']).write_bytes(path.read_bytes());self.descriptor['bases'][row['path']]=None;self.descriptor['objects'][row['path']]=row['sha256']
        self.save()
    def tearDown(self): self.tmp.cleanup()
    def save(self):
        data=json.dumps(self.descriptor,sort_keys=True).encode();(self.stage/'stage.json').write_bytes(data)
        entries=[{'path':p,'base':v,'after':self.descriptor['objects'].get(p)} for p,v in self.descriptor['bases'].items()]
        self.selection={'version':1,'stages':[{'id':'one','sha256':audit.digest(data)}],'entries':entries}
        self.save_selection()
    def save_selection(self):
        data=json.dumps(self.selection,sort_keys=True).encode();self.selection_path=self.root/'selection.json';self.selection_path.write_bytes(data);self.pin=audit.digest(data)
    def check(self): return audit.check(self.snapshot,self.selection_path,self.pin,[self.stage/'stage.json'])
    def test_exact_content_and_delete(self):
        self.assertEqual((self.check()['writes'],self.check()['deletes']),(2,1))
    def test_tamper_missing_and_deleted(self):
        target=self.snapshot/vectors['files'][0]['path'];target.write_text('abd')
        with self.assertRaises(ValueError): self.check()
        target.unlink()
        with self.assertRaises((ValueError,FileNotFoundError)): self.check()
        target.write_text('abc');gone=self.snapshot/vectors['deleted'];gone.parent.mkdir(parents=True);gone.write_text('present')
        with self.assertRaises(ValueError): self.check()
    def test_wrong_pins_and_missing_or_extra_selection(self):
        with self.assertRaises(ValueError): audit.check(self.snapshot,self.selection_path,'0'*64,[self.stage/'stage.json'])
        self.selection['stages'][0]['sha256']='0'*64;self.save_selection()
        with self.assertRaises(ValueError): self.check()
        self.save();self.selection['entries'].pop();self.save_selection()
        with self.assertRaises(ValueError): self.check()
        self.save();self.selection['entries'].append({'path':'extra','base':None,'after':None});self.save_selection()
        with self.assertRaises(ValueError): self.check()
    def test_missing_base_object_and_alias(self):
        self.descriptor['bases'].pop(vectors['files'][0]['path']);self.save()
        with self.assertRaises(ValueError): self.check()
        self.setUpFresh()
        obj=self.stage/'objects'/vectors['files'][0]['sha256'];obj.write_text('bad')
        with self.assertRaises(ValueError): self.check()
        obj.write_text('abc');self.selection['entries'].append({'path':'ALPHA/a.txt','base':None,'after':None});self.save_selection()
        with self.assertRaises(ValueError): self.check()
    def setUpFresh(self):
        self.tmp.cleanup();self.setUp()
    def test_symlink_refused(self):
        path=self.snapshot/vectors['files'][0]['path'];path.unlink()
        try: os.symlink(self.stage/'objects'/vectors['files'][0]['sha256'],path)
        except (OSError,NotImplementedError): self.skipTest('symlinks unavailable')
        with self.assertRaises(ValueError): self.check()
    def test_duplicate_json_and_parent_path_refused(self):
        raw=b'{"version":1,"version":1,"stages":[],"entries":[]}'
        self.selection_path.write_bytes(raw);self.pin=audit.digest(raw)
        with self.assertRaises(ValueError): self.check()
        self.save();self.selection['entries'].append({'path':'alpha','base':None,'after':None});self.save_selection()
        with self.assertRaises(ValueError): self.check()
    def test_prerequisite_exact_and_bad_bytes(self):
        witness=self.snapshot/'source'/'api.rs';witness.parent.mkdir();witness.write_text(vectors['files'][0]['text'])
        self.selection['prerequisites']=[{'path':'source/api.rs','sha256':vectors['files'][0]['sha256']}];self.save_selection()
        self.assertEqual(self.check()['prerequisites'],1)
        witness.write_text('other')
        with self.assertRaises(ValueError): self.check()
        witness.unlink()
        with self.assertRaises((ValueError,FileNotFoundError)): self.check()
    def test_prerequisite_collision_invalid_and_symlink(self):
        row={'path':vectors['files'][0]['path'],'sha256':vectors['files'][0]['sha256']}
        for paths in [[row],[dict(row,path='ALPHA/a.txt')],[dict(row,path='alpha')],[dict(row,path='new/a'),dict(row,path='NEW/A')],[dict(row,path='../bad')],[dict(row,sha256='x')]]:
            self.selection['prerequisites']=paths;self.save_selection()
            with self.assertRaises((ValueError,FileNotFoundError)): self.check()
        witness=self.snapshot/'source';witness.mkdir();path=witness/'api.rs'
        try: os.symlink(self.stage/'objects'/vectors['files'][0]['sha256'],path)
        except (OSError,NotImplementedError): self.skipTest('symlinks unavailable')
        self.selection['prerequisites']=[dict(row,path='source/api.rs')];self.save_selection()
        with self.assertRaises(ValueError): self.check()
    def test_prerequisite_format_optional(self):
        self.assertEqual(self.check()['prerequisites'],0)
        for value in [None,{},[{'path':'x'}],[{'path':'x','sha256':'0'*64,'extra':True}]]:
            self.selection['prerequisites']=value;self.save_selection()
            with self.assertRaises(ValueError): self.check()
    def test_missing_descriptor_and_alias_stage(self):
        with self.assertRaises(ValueError): audit.check(self.snapshot,self.selection_path,self.pin,[])
        self.selection['stages'].append({'id':'ONE','sha256':'0'*64});self.save_selection()
        with self.assertRaises(ValueError): self.check()

if __name__=='__main__': unittest.main()
