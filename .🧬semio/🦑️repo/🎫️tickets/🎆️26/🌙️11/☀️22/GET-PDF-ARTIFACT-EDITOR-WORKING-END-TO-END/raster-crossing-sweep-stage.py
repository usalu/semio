from pathlib import Path
import re,sys
root=Path(__file__).parent
p=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🖼️page-picture/🦀️.rs")
s=p.read_text();m=re.search(r'^    fn coverage\([\s\S]+?^    \}',s,re.M);assert m
old=m[0];a=old.index('        let mut crossings:');b=old.index('        Ok(Mask {',a);new=old[:a]+(root/('raster-crossing-slab-body.rs' if '--slab' in sys.argv else 'raster-crossing-sweep-ref.rs' if '--refs' in sys.argv else 'raster-crossing-sweep-merged.rs' if '--merged' in sys.argv else 'raster-crossing-sweep-body.rs')).read_text()+old[b:];new=new.replace('fn coverage(', 'fn coverage_sweep(',1)
out=root/'🗑️generated';out.mkdir(exist_ok=True);(out/'raster-crossing-original.rs').write_text(old);(out/'raster-crossing-sweep.rs').write_text(new);print('staged exact coverage sweep')
