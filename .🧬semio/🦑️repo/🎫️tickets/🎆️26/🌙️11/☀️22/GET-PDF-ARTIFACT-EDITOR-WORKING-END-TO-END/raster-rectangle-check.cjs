const a=require('node:assert/strict'),f=require('node:fs'),p=require('node:path');
const {spawnSync}=require('node:child_process');
const raster=f.readFileSync(p.join(process.argv[2],'🖼️page-picture','🦀️.rs'),'utf8');
const alloc=raster.match(/^    fn coverage\([\s\S]+?^    \}/m)?.[0];
a(alloc);
const types=raster.slice(raster.indexOf('struct Mask {'),raster.indexOf('fn mask_intersects'));
const picture=raster.slice(raster.indexOf('struct Picture {'),raster.indexOf('impl Picture {'));
const subrows=raster.match(/^const SUBROWS: usize = \d+;/m)?.[0];
a(subrows);
const candidate=raster.match(/^fn rect_coverage[\s\S]+?^\}/m)?.[0];
a.ok(candidate,'real mounted rectangle coverage');
const fastPath=/\n        if let \[contour\] = contours \{\n            if rect_coverage\(&mut mask, contour, rows\) \{ return Ok\(mask\); \}\n        \}$/m;
a.ok(fastPath.test(alloc));
const baseline=alloc.replace(fastPath,'');
const adapted=alloc.replace('fn coverage(','fn candidate_coverage(');
const neutral=JSON.parse(f.readFileSync(p.join(__dirname,'raster-rectangle-cases.json'),'utf8'));
const rustNumbers=values=>values.map(value=>Number.isInteger(value)?value+'.0':String(value));
const body=`
fn check(canvas:&Picture, contours:&[Contour]) {
    for even_odd in [false,true] {
        let baseline=canvas.coverage(contours,even_odd).unwrap();
        let candidate=canvas.candidate_coverage(contours,even_odd).unwrap();
        assert_eq!((candidate.left,candidate.top,candidate.width,candidate.height),(baseline.left,baseline.top,baseline.width,baseline.height));
        assert_eq!(candidate.values,baseline.values,"{contours:?}");
    }
}
fn rectangle(x:f64,y:f64,w:f64,h:f64)->Contour {
    vec![(x,y),(x+w,y),(x+w,y+h),(x,y+h)]
}
fn neutral_case(id:&str,x:f64,y:f64,right:f64,bottom:f64,expected:&[f64]) {
    let picture=Picture{width:3,height:3,pixels:Vec::new()};
    let mask=picture.candidate_coverage(&[rectangle(x,y,right-x,bottom-y)],false).unwrap();
    let actual=(0..9).map(|pos|mask.at(pos%3,pos/3)).collect::<Vec<_>>();
    assert_eq!(actual,expected,"{id}");
}
fn main() {
    ${neutral.map(c=>'neutral_case('+JSON.stringify(c.id)+','+rustNumbers(c.bounds).join(',')+',&['+rustNumbers(c.expected).join(',')+']);').join('\n    ')}
    let canvas=Picture{width:17,height:21,pixels:Vec::new()};
    let canonical=rectangle(0.25,0.5,2.50,2.);
    assert_eq!(canvas.candidate_coverage(&[canonical],false).unwrap().values,
        vec![0.375,0.5,0.375,0.75,1.0,0.75,0.375,0.5,0.375]);
    let cases=[vec![(0.,0.),(2.,2.),(2.,0.),(0.,2.)],vec![(0.,0.),(2.,1.),(3.,3.),(1.,2.)],
        vec![(0.,0.),(3.,0.),(2.,1.),(1.,3.)],vec![(1.,1.),(1.,1.),(1.,1.),(1.,1.)]];
    for case in cases{check(&canvas,&[case]);}
    let mut random=0x5C2F_11A1u32;
    let mut sample=||{random^=random<<13;random^=random>>17;random^=random<<5;f64::from(random%199_999)/3944.0-20.0};
    for phase in 0..1800 {
        let mut shape=rectangle(sample(),sample(),sample(),sample());
        if phase%2==0{shape.reverse();}
        let rotate=phase%4;
        shape.rotate_left(rotate);
        if phase%3==0{shape.push(shape[0]);}
        check(&canvas,&[shape]);
    }
    let large=Picture{width:1024,height:1024,pixels:Vec::new()};
    let rectangle=[rectangle(12.25,3.125,1000.5,1012.77)];
    let start=std::time::Instant::now();
    for _ in 0..40 {std::hint::black_box(large.coverage(&rectangle,false).unwrap());}
    let old=start.elapsed();
    let start=std::time::Instant::now();
    for _ in 0..40 {std::hint::black_box(large.candidate_coverage(&rectangle,false).unwrap());}
    println!("rectangle coverage old={old:?}, direct={:?}",start.elapsed());
}
`;
const code=[`#![allow(dead_code)]
type Point=(f64,f64);type Contour=Vec<Point>;
`,subrows,types,picture,candidate,'impl Picture {',baseline,adapted,'}',body].join('\n');
const generated=p.join(__dirname,'🗑️generated'), src=p.join(generated,'raster-rectangle-check.rs');
const out=p.join(generated,process.platform==='win32'?'raster-rectangle-check.exe':'raster-rectangle-check');
f.writeFileSync(src,code);
a.equal(spawnSync('rustup',['run','nightly-2026-07-20','rustc','--edition=2021','-C','opt-level=1',src,'-o',out],{stdio:'inherit'}).status,0);
a.equal(spawnSync(out,[],{stdio:'inherit'}).status,0);
console.log('canonical coverage and 1800 randomized shapes agreed with the real raster');
