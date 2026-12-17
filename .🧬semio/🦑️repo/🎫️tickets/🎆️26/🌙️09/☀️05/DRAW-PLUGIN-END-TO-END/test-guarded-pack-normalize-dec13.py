"""🧪 Exercise provider-neutral guarded pack normalization."""
import hashlib, unittest
from guarded_pack_normalize_dec13 import normalize

def sha(value): return hashlib.sha256(value).hexdigest()
class Source:
    def __init__(self, rows): self.rows=rows
    def entries(self): return [row[0] for row in self.rows]
    def read(self, path): return next((data,executable) for name,data,executable in self.rows if name==path)

class PackTests(unittest.TestCase):
    def test_exact_changed_roster_and_defensive_refusal(self):
        proposal={'version':1,'id':'fixture','lane':'agent','title':'Fixture',
                  'bases':{'keep':sha(b'same'),'dir/new':None,'edit':sha(b'old')},
                  'outputs':{'keep':sha(b'same'),'dir/new':sha(b'new'),'edit':sha(b'changed')}}
        source=Source([('keep',b'same',False),('dir/new',b'new',False),('edit',b'changed',False)])
        official,rows=normalize(proposal,source)
        self.assertEqual(list(official['bases']),['dir/new','edit','keep'])
        self.assertEqual([x['path'] for x in rows if x['changed']],['dir/new','edit'])
        for bad in ('../escape','C:/x','/absolute','a\\b','a//b','a/../b','node_modules/x'):
            broken={**proposal,'bases':{bad:None},'outputs':{bad:sha(b'x')}}
            with self.assertRaises(ValueError):normalize(broken,Source([(bad,b'x',False)]))
        with self.assertRaises(ValueError):normalize(proposal,Source(source.rows+[source.rows[0]]))
        with self.assertRaises(ValueError):normalize(proposal,Source([('edit',b'changed',False)]))
        with self.assertRaises(ValueError):normalize(proposal,Source([('keep',b'tampered',False),*source.rows[1:]]))
        collision={**proposal,'bases':{'A':None,'a':None},'outputs':{'A':sha(b'x'),'a':sha(b'y')}}
        with self.assertRaises(ValueError):normalize(collision,Source([('A',b'x',False),('a',b'y',False)]))

if __name__=='__main__':unittest.main()
