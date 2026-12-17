"""📦️ Stage one funded Boolean scratch variant against its exact authored source."""
from pathlib import Path
import difflib,hashlib,sys
p=Path(__file__).resolve().parent;source=Path('✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene/🔀️booleans/🦀️.rs');rows={'doubling':('draw-boolean-results-vector-dec12.rs','5d0635dabc38b3aac30c4f2d49b0d130257204d27617daab636ebac7d33d0205'),'exact':('draw-boolean-results-exact-dec12.rs','99093c4024248e960c2f3780371c763a849e26395d4832dc977d26c7a6a93cb8'),'grouped':('draw-boolean-node-scratch-dec12.rs','698801cb13fa23cfb9b3d7720fc37779dd336d881a682d0b0df2ebd7018e0234'),'pages':('draw-boolean-scratch-pages-dec12.rs','6d6863e787ef10712c792d4771e50eac32f1e7478cfd5b99e2412bf6e302f2dc'),'allpages':('draw-boolean-all-pages-dec12.rs','c9557378782e8aff9fa8fefe9a2c9dd227099e9434d3f410c7c35ec1f1f3a9c4')}
kind=sys.argv[1];name,expected=rows[kind];old=source.read_bytes();new=(p/name).read_bytes();assert hashlib.sha256(old).hexdigest()=='b7bb5b57f0b217a2f2cc2c3202cc8293b845e353759196d951f2693de18d8124';assert hashlib.sha256(new).hexdigest()==expected
patch=''.join(difflib.unified_diff(old.decode().splitlines(keepends=True),new.decode().splitlines(keepends=True),fromfile='a/'+str(source),tofile='b/'+str(source)))
dst=p/('draw-boolean-scratch-'+kind+'-dec12.guarded.patch');dst.write_text(patch);print(dst)
