from pathlib import Path
import subprocess,tempfile,re
root=Path(__file__).parent
p=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🖼️page-picture/🦀️.rs");s=p.read_text();old=re.search(r'^    fn coverage\([\s\S]+?^    \}',s,re.M)[0];assert old==(root/'🗑️generated/raster-crossing-original.rs').read_text();a=old.index('        let mut crossings:');b=old.index('        Ok(Mask {',a)
def variant(name,file):return (old[:a]+(root/file).read_text()+old[b:]).replace('fn coverage(',f'fn {name}(',1)
types=s[s.index('struct Mask {'):s.index('impl Picture {')];rect=re.search(r'^impl RectCoverage \{[\s\S]+?^\}',s,re.M)[0];subrows=re.search(r'^const SUBROWS: usize = \d+;',s,re.M)[0];edge=(root/'raster-crossing-sweep-candidate.rs').read_text();driver=(root/'raster-crossing-sweep-driver.rs').read_text();cut=driver.index(' let mut times_old=');driver=driver[:cut]+r"""
 let triangle=[vec![(0.,0.),(30.,5.),(15.,29.)]];
 for (name,p,shape,repetitions) in [("dense",&large,many.as_slice(),1usize),("triangle",&pic,triangle.as_slice(),500usize)] {
  let mut times:[Vec<u128>;5]=std::array::from_fn(|_|Vec::new());
  for round in 0..20 { for offset in 0..5 {let variant=std::hint::black_box((round+offset)%5);let t=std::time::Instant::now();for _ in 0..repetitions {let source=std::hint::black_box(p);let contour=std::hint::black_box(shape);let mask=match variant{0=>source.coverage(contour,false),1=>source.coverage_sweep(contour,false),2=>source.coverage_merged(contour,false),3=>source.coverage_refs(contour,false),_=>source.coverage_slab(contour,false)}.unwrap();std::hint::black_box(mask);}times[variant].push(t.elapsed().as_nanos());}}
  for t in &mut times {t.sort_unstable();}println!("{name} alternating_20_median_ns old={} separate={} merged={} refs={} slab={}",times[0][10],times[1][10],times[2][10],times[3][10],times[4][10]);
 }
 let mut mixed:Vec<Vec<Contour>>=Vec::new();for i in 0..96 {let x=((i*43)%530) as f64-15.;let y=((i*29)%530) as f64-15.;let shape=match i%5{0=>vec![(x,y),(x+40.,y+4.),(x+10.,y+37.)],1=>vec![(-20.,y),(15.,y+2.),(7.,y+30.)],2=>vec![(600.,y),(620.,y+5.),(610.,y+25.)],3=>rect(x,y,20.,10.),_=>vec![(x,y),(x+70.,y+30.),(x-10.,y+25.),(x+30.,y-10.)]};mixed.push(vec![shape]);}
 for shape in &mixed {let a=large.coverage(shape,false).unwrap();for b in [large.coverage_sweep(shape,false).unwrap(),large.coverage_merged(shape,false).unwrap(),large.coverage_refs(shape,false).unwrap(),large.coverage_slab(shape,false).unwrap()] {assert_eq!((a.left,a.top,a.width,a.height),(b.left,b.top,b.width,b.height));for y in 0..a.height{for x in 0..a.width{assert_eq!(a.at_local(x,y).to_bits(),b.at_local(x,y).to_bits());}}}}
 let mut mixed_times:[Vec<u128>;5]=std::array::from_fn(|_|Vec::new());
 for round in 0..20 {for offset in 0..5 {let variant=std::hint::black_box((round+offset)%5);let t=std::time::Instant::now();for _ in 0..3{for shape in &mixed {let source=std::hint::black_box(&large);let shape=std::hint::black_box(shape.as_slice());let mask=match variant{0=>source.coverage(shape,false),1=>source.coverage_sweep(shape,false),2=>source.coverage_merged(shape,false),3=>source.coverage_refs(shape,false),_=>source.coverage_slab(shape,false)}.unwrap();std::hint::black_box(mask);}}mixed_times[variant].push(t.elapsed().as_nanos());}}
 for t in &mut mixed_times{t.sort_unstable();}println!("mixed_96x3_alternating_20_median_ns old={} separate={} merged={} refs={} slab={}",mixed_times[0][10],mixed_times[1][10],mixed_times[2][10],mixed_times[3][10],mixed_times[4][10]);
}
"""
source=driver.replace('// @SOURCE@','\n'.join([subrows,types,rect,edge,'impl Picture {',old,variant('coverage_sweep','raster-crossing-sweep-body.rs'),variant('coverage_merged','raster-crossing-sweep-merged.rs'),variant('coverage_refs','raster-crossing-sweep-ref.rs'),variant('coverage_slab','raster-crossing-slab-body.rs'),'}']))
with tempfile.TemporaryDirectory(prefix='raster-compare-',dir=root/'🗑️generated') as d:
 d=Path(d);rs=d/'main.rs';exe=d/'test';rs.write_text(source);subprocess.run(['rustup','run','nightly-2026-07-20','rustc','--edition=2021','-C','opt-level=2','-A','warnings',str(rs),'-o',str(exe)],check=True,timeout=60);subprocess.run([str(exe)],check=True,timeout=60)
