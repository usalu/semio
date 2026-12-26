import re,json,sys
X='✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any'
D=X+'/🧬️schema/🎯️selection/🪄️refinement'
def sub(path,old,new,count=1):
    s=open(path,encoding='utf-8').read()
    assert s.count(old)==count,(path,old,s.count(old))
    open(path,'w',encoding='utf-8').write(s.replace(old,new))
r=D+'/🦀️.rs'
sub(r,"//! passes per axis with the variance of a Gaussian of `sigma = radius / 2`. Every","//! passes per axis with the variance of a Gaussian of `sigma = radius / 2`. Border is the grown coverage minus the\n//! shrunk coverage. Every")
sub(r,"pub enum RasterRefinement{Grow,Shrink,Feather}","pub enum RasterRefinement{Grow,Shrink,Feather,Border}")
sub(r,'"feather"=>Some(Self::Feather),','"feather"=>Some(Self::Feather),"border"=>Some(Self::Border),')
sub(r,"Self::Grow=>radius,Self::Shrink","Self::Grow|Self::Border=>radius,Self::Shrink")
sub(r,"Self::Feather=>2*BOX_PASSES,_=>2}","Self::Feather=>2*BOX_PASSES,Self::Border=>4,_=>2}")
sub(r,"    #[doc(hidden)] pub ring:Vec<u32>,\n","    #[doc(hidden)] pub ring:Vec<u32>,\n    untouched:Vec<u16>,\n")
sub(r,"Ok(area*size_of::<u16>()+ring*size_of::<u32>())","let planes=if kind==RasterRefinement::Border{2}else{1};\n        Ok(planes*area*size_of::<u16>()+ring*size_of::<u32>())")
sub(r,"let(mut plane,mut ring)=(Vec::new(),Vec::new());","let(mut plane,mut ring,mut untouched)=(Vec::new(),Vec::new(),Vec::new());")
sub(r,'        ring.resize(capacity,0);\n','        ring.resize(capacity,0);\n        if kind==RasterRefinement::Border{untouched.try_reserve_exact(area).map_err(|_|"selection refinement reservation failed")?;}\n')
sub(r,"alpha,plane,ring,stage:0","alpha,plane,ring,untouched,stage:0")
sub(r,"self.plane.capacity()*size_of::<u16>()+self.ring.capacity()","(self.plane.capacity()+self.untouched.capacity())*size_of::<u16>()+self.ring.capacity()")
sub(r,"self.plane.len()*size_of::<u16>()+self.ring.len()","(self.plane.len()+self.untouched.len())*size_of::<u16>()+self.ring.len()")
sub(r,"fn total(&self)->usize{self.area()*(self.kind.passes()+2)}","fn loads(&self)->usize{if self.kind==RasterRefinement::Border{2}else{1}}\n    fn total(&self)->usize{self.area()*(self.kind.passes()+1+self.loads())}")
sub(r,"0=>{self.plane.push(u16::from(coverage[self.source_index(self.cursor)])*257);self.write_bytes+=2;self.cursor+=1;self.completed+=1;if self.cursor==self.area(){self.cursor=0;self.stage=1;}}",
"0=>{let value=u16::from(coverage[self.source_index(self.cursor%self.area())])*257;if self.cursor<self.area(){self.plane.push(value);}else{self.untouched.push(value);}self.write_bytes+=2;self.cursor+=1;self.completed+=1;if self.cursor==self.loads()*self.area(){self.cursor=0;self.stage=1;}}")
sub(r,"_=>{if let Some(target)=self.target_index(self.cursor){coverage[target]=((u32::from(self.plane[self.cursor])+128)/257) as u8;",
"_=>{if let Some(target)=self.target_index(self.cursor){let value=if self.kind==RasterRefinement::Border{self.untouched[self.cursor].saturating_sub(self.plane[self.cursor])}else{self.plane[self.cursor]};coverage[target]=((u32::from(value)+128)/257) as u8;")
sub(r,"let vertical=self.pass>=self.kind.passes()/2;","let vertical=if self.kind==RasterRefinement::Border{self.pass%2==1}else{self.pass>=self.kind.passes()/2};")
sub(r,"self.line=0;self.pass+=1;if","self.line=0;self.pass+=1;if self.kind==RasterRefinement::Border&&self.pass==2{std::mem::swap(&mut self.plane,&mut self.untouched);}if")
sub(r,"if if self.kind==RasterRefinement::Grow{back<=value}","if if self.kind==RasterRefinement::Grow||(self.kind==RasterRefinement::Border&&self.pass<2){back<=value}")
t=D+'/🧪️tests/🦀️.rs'
sub(t,"RasterRefinement::Shrink,RasterRefinement::Feather]","RasterRefinement::Shrink,RasterRefinement::Feather]",1)
fx=D+'/🧪️tests/🧫️fixtures/🔣️.json'
f=json.load(open(fx,encoding='utf-8'))
W,H=f['width'],f['height']
def decode(spans):
    c=[0]*(W*H)
    for s,l,a in spans: c[s:s+l]=[a]*l
    return c
def encode(c):
    out=[];i=0
    while i<len(c):
        j=i
        while j<len(c) and c[j]==c[i]: j+=1
        if c[i]: out.append([i,j-i,c[i]])
        i=j
    return out
src=decode(f['selection'])
def extreme(c,r,fn):
    a=[fn(c[y*W+max(0,x-r):y*W+min(W,x+r+1)]) for y in range(H) for x in range(W)]
    return [fn(a[yy*W+x] for yy in range(max(0,y-r),min(H,y+r+1))) for y in range(H) for x in range(W)]
for case in f['cases']:
    if case['method'] in('grow','shrink'):
        assert encode(extreme(src,case['radius'],max if case['method']=='grow' else min))==case['spans'],case
new=[{'method':'border','radius':r,'spans':encode([a-b for a,b in zip(extreme(src,r,max),extreme(src,r,min))])} for r in (1,2)]
text=open(fx,encoding='utf-8').read()
last=next(c for c in f['cases'] if c['method']=='feather')
i=text.index('"cases"');i=text.index('[',i)+1
ins=''.join('\n    '+json.dumps(c,separators=(',',':')).replace('"method":','"method": ').replace('"radius":',' "radius": ').replace('"spans":',' "spans": ')+',' for c in new)
open(fx,'w',encoding='utf-8').write(text[:i]+ins+text[i:])
json.load(open(fx,encoding='utf-8'))
ts=D+'/🧪️tests/🟦️.ts'
sub(ts,'row.method !== "feather")) {','row.method === "grow" || row.method === "shrink")) {')
sub(ts,"// Feather is three box passes","// Border is the grown coverage minus the shrunk coverage, both taken per threshold level from libvips.\nfor (const row of fixture.cases.filter((row) => row.method === \"border\")) {\n  test(`border ${row.radius} equals libvips dilation minus erosion`, async () => {\n    const sum = async (erode: boolean) => {\n      const total = new Uint8Array(width * height);\n      for (const level of [...new Set(source.filter(Boolean))].sort((a, b) => a - b)) {\n        const binary = image(source.map((value) => (value >= level ? 255 : 0)));\n        const morphed = await bytes(erode ? binary.erode(row.radius) : binary.dilate(row.radius));\n        morphed.forEach((value, index) => value && (total[index] = level));\n      }\n      return total;\n    };\n    const [grown, shrunk] = [await sum(true), await sum(false)];\n    expect(decode(row.spans)).toEqual(grown.map((value, index) => value - shrunk[index]));\n  });\n}\n\n// Feather is three box passes")
p=X+'/✏️editor/📌️panels/🔍️inspection/🌈️operations/🦀️.rs'
sub(p,'("select-feather", "feather", labels.selection_feather, refinable), ','("select-feather", "feather", labels.selection_feather, refinable), ("select-border", "border", labels.selection_border, refinable), ')
tm=X+'/✏️editor/🗣️terminology/🦀️.rs'
sub(tm,'        selection_feather: native_en "Feather Selection",','        selection_border: native_en "Border Selection", native_de "Auswahlrand", reuse none;\n        selection_feather: native_en "Feather Selection",') if False else None
line=[l for l in open(tm,encoding='utf-8').read().split('\n') if 'selection_feather:' in l][0]
sub(tm,line,line+'\n'+line.replace('selection_feather','selection_border').replace('Feather Selection','Border Selection').replace('Weiche Auswahlkante','Auswahlrand'))
s=X+'/✏️editor/🎮️commands/🎯️select-pixels/🧬️schema/🔣️.json'
sub(s,'"grow","shrink","feather",','"grow","shrink","feather","border",')
sub(s,'grow, shrink and feather refine','grow, shrink, feather and border refine')
sub(s,'all/invert/none/grow/shrink/feather','all/invert/none/grow/shrink/feather/border')
