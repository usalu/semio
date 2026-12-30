from pathlib import Path
import re
root = Path(__file__).parent
source = Path("🧰️framework/🔨️modules/🔲️pixels/🧮️png-filters-and-samples/🦀️.rs").read_text()
native = []
for name in ("paeth", "filter_row", "accumulate_scores", "choose_filter"):
    match = re.search(r"^(?:pub\(super\) )?fn " + name + r"\([\s\S]+?\n}\n", source, re.M)
    assert match, name
    native.append(match.group().replace("pub(super) fn", "fn"))
test = r'''
fn main() {
    for (width,height,mode) in [(1,7,0),(17,5,1),(16384,2,2),(39,7,3)] {
        let len=width*height*4;
        let mut seed=1234567u32;
        let data:Vec<u8>=(0..len).map(|i| { seed=seed.wrapping_mul(1664525).wrapping_add(1013904223); match mode {0=>0,1=>(i*31) as u8,2=>(seed>>24) as u8,_=>if i%4==3 { 255 } else { (i/width) as u8 } } }).collect();
        let stride=width*4;
        let mut expected=Vec::new();
        for row in 0..height {
            let cur=&data[row*stride..(row+1)*stride];
            let prev=if row==0 {None} else {Some(&data[(row-1)*stride..row*stride])};
            let mut filtered=vec![0;stride];
            let kind=choose_filter(cur,prev,4,&mut filtered);
            expected.push(kind); expected.extend(filtered);
        }
        for budget in [1,3,257,4096] {
            let mut filter=SlicedFilter::new();
            let mut assembled=Vec::new();
            let mut chunk=Vec::with_capacity(budget+1);
            assert_eq!(filter.advance(&data,width,height,&mut chunk,0),Ok(0));
            while filter.state!=FilterState::Done {
                let spent=filter.advance(&data,width,height,&mut chunk,budget).unwrap();
                assert!(spent>0 && spent<=budget && chunk.len()<=budget+1);
                assert!(filter.emitted<=len);
                assembled.extend(chunk.drain(..));
            }
            assert_eq!(assembled,expected); assert_eq!(filter.emitted,len);
            assert_eq!(filter.advance(&data,width,height,&mut chunk,1),Err("terminal"));
        }
        for steps in [1, stride, stride+1] {
            let mut filter=SlicedFilter::new(); let mut chunk=Vec::new();
            filter.advance(&data,width,height,&mut chunk,steps).unwrap();
            filter.cancel(); let count=chunk.len();
            assert_eq!(filter.advance(&data,width,height,&mut chunk,1),Err("terminal"));
            assert_eq!(chunk.len(),count);
        }
    }
    let mut f=SlicedFilter::new(); let mut out=Vec::new();
    assert_eq!(f.advance(&[],usize::MAX,1,&mut out,1),Err("extent"));
    assert_eq!(f.advance(&[0;4],1,2,&mut out,1),Err("extent"));
    println!("adaptive sliced exact tests passed");
}
'''
out = root / "🗑️generated" / "png-adaptive-sliced-check.rs"
out.parent.mkdir(exist_ok=True)
out.write_text("\n".join(native) + (root / "png-adaptive-sliced.rs").read_text() + test)
