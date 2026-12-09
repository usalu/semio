import os,sys,tempfile,unittest
sys.path.insert(0,os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import clone

class CloneLaw(unittest.TestCase):
    def test_clone_never_links_and_is_independent(self):
        with tempfile.TemporaryDirectory() as d:
            src=os.path.join(d,"src.txt");dst=os.path.join(d,"sub","dst.txt")
            open(src,"w").write("live bytes")
            clone.put(src,dst)
            self.assertEqual(os.stat(src).st_nlink,1)
            self.assertEqual(os.stat(dst).st_nlink,1)
            self.assertNotEqual(os.stat(src).st_ino,os.stat(dst).st_ino)
            open(dst,"a").write(" edited")
            self.assertEqual(open(src).read(),"live bytes")

    def test_put_replaces_an_existing_destination(self):
        with tempfile.TemporaryDirectory() as d:
            src=os.path.join(d,"a");dst=os.path.join(d,"b")
            open(src,"w").write("new");open(dst,"w").write("old")
            clone.put(src,dst)
            self.assertEqual(open(dst).read(),"new")

if __name__=="__main__":unittest.main()
