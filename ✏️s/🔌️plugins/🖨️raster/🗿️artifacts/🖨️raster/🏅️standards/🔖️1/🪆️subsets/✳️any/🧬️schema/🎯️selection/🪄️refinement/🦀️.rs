//! 🪄️ Chunked grow, shrink, feather, border, smooth, contrast and colour range over partial selection coverage.
//!
//! Grow and shrink take the maximum and minimum over a square of side `2 * radius + 1`. Feather is three extended box
//! passes per axis with the variance of a Gaussian of `sigma = radius / 2`. Border is the grown coverage minus the
//! shrunk coverage. Smooth is a box mean of side `2 * radius + 1` steepened `radius + 1` times around one half, which rounds
//! corners and drops specks; contrast steepens the coverage itself `100 / (101 - radius)` times, `radius` capped at 100,
//! at one multiplication and one division a pixel. Every filter extends the canvas by its edge
//! pixels, costs constant work per pixel of the affected window and only allocates that window.
//!
//! 🔗 Extended box filter: <https://www.mia.uni-saarland.de/Publications/gwosdek-ssvm11.pdf>
use semio_framework_pixels::editing::PixelProgress;
use std::mem::size_of;

pub const RASTER_SELECTION_RADIUS_MAXIMUM:u32=256;
const BOX_PASSES:usize=3;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum RasterRefinement{Grow,Shrink,Feather,Border,Smooth,Contrast}
impl RasterRefinement{
    pub fn from_method(method:&str)->Option<Self>{match method{"grow"=>Some(Self::Grow),"shrink"=>Some(Self::Shrink),"feather"=>Some(Self::Feather),"border"=>Some(Self::Border),"smooth"=>Some(Self::Smooth),"contrast"=>Some(Self::Contrast),_=>None}}
    fn box_reach(radius:usize)->usize{(radius.max(1)-1)/2}
    fn reach(self,radius:usize)->usize{if self==Self::Smooth{radius}else{Self::box_reach(radius)}}
    fn margin(self,radius:usize)->usize{match self{Self::Grow|Self::Border|Self::Smooth=>radius,Self::Shrink|Self::Contrast=>1,Self::Feather=>BOX_PASSES*(Self::box_reach(radius)+1)}}
    fn passes(self)->usize{match self{Self::Feather=>2*BOX_PASSES,Self::Border=>4,Self::Contrast=>0,_=>2}}
    fn ring_capacity(self,radius:usize,length:usize)->usize{length.min(match self{Self::Feather|Self::Smooth=>2*self.reach(radius)+3,Self::Contrast=>0,_=>2*radius+1})}
    /// 📈️ The factor around one half that the finished coverage is steepened by, as numerator and denominator.
    fn steepness(self,radius:usize)->Option<(i64,i64)>{match self{Self::Smooth=>Some((radius as i64+1,1)),Self::Contrast=>Some((100,101-radius.min(100) as i64)),_=>None}}
}

/// 🔲️ Half-open pixel rectangle that holds every covered pixel.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct RasterSelectionBounds{pub left:usize,pub top:usize,pub right:usize,pub bottom:usize}
impl RasterSelectionBounds{
    /// ➕️ Widens `bounds` by one row-major run on a canvas `width` pixels wide.
    pub fn include_span(bounds:&mut Option<Self>,start:usize,length:usize,width:usize){
        if length==0||width==0{return;}
        let(first,last)=(start/width,(start+length-1)/width);
        let(left,right)=if first==last{(start%width,(start+length-1)%width+1)}else{(0,width)};
        let next=Self{left,top:first,right,bottom:last+1};
        *bounds=Some(bounds.map_or(next,|old|Self{left:old.left.min(next.left),top:old.top.min(next.top),right:old.right.max(next.right),bottom:old.bottom.max(next.bottom)}));
    }
}

/// 🪟️ Filtered rectangle. Feather reaches past the canvas so that its passes together see one edge extension.
#[derive(Clone,Copy)]
struct Window{left:isize,top:isize,columns:usize,rows:usize}
impl Window{
    fn new(bounds:RasterSelectionBounds,kind:RasterRefinement,radius:usize,width:usize,height:usize)->Self{
        let margin=kind.margin(radius) as isize;
        let(mut left,mut top,mut right,mut bottom)=(bounds.left as isize-margin,bounds.top as isize-margin,bounds.right as isize+margin,bounds.bottom as isize+margin);
        if kind!=RasterRefinement::Feather{(left,top,right,bottom)=(left.max(0),top.max(0),right.min(width as isize),bottom.min(height as isize));}
        Self{left,top,columns:(right-left) as usize,rows:(bottom-top) as usize}
    }
    fn position(self,index:usize)->(isize,isize){(self.left+(index%self.columns) as isize,self.top+(index/self.columns) as isize)}
}

/// 🧵️ Resumable in-place refinement of one canvas coverage buffer; every work unit moves at most one sample.
pub struct RasterRefinementJob{
    kind:RasterRefinement,
    radius:usize,
    canvas_width:usize,
    canvas_height:usize,
    window:Window,
    alpha:u64,
    #[doc(hidden)] pub plane:Vec<u16>,
    #[doc(hidden)] pub ring:Vec<u32>,
    untouched:Vec<u16>,
    stage:u8,
    pass:usize,
    line:usize,
    cursor:usize,
    out:usize,
    loaded:usize,
    primed:usize,
    head:usize,
    held:usize,
    sum:u64,
    completed:usize,
    write_bytes:usize,
    work_units:usize,
}

impl RasterRefinementJob{
    fn layout(width:u32,height:u32,bounds:RasterSelectionBounds,kind:RasterRefinement,radius:u32)->Result<(Window,usize,usize),&'static str>{
        if !(1..=RASTER_SELECTION_RADIUS_MAXIMUM).contains(&radius){return Err("selection radius must be 1-256");}
        let(width,height,radius)=(width as usize,height as usize,radius as usize);
        if bounds.left>=bounds.right||bounds.top>=bounds.bottom||bounds.right>width||bounds.bottom>height{return Err("selection bounds are outside the canvas");}
        let window=Window::new(bounds,kind,radius,width,height);
        let ring=kind.ring_capacity(radius,window.columns).max(kind.ring_capacity(radius,window.rows));
        Ok((window,window.columns*window.rows,ring))
    }
    /// 📏️ Bytes [`Self::new`] reserves.
    pub fn capacity_bytes(width:u32,height:u32,bounds:RasterSelectionBounds,kind:RasterRefinement,radius:u32)->Result<usize,&'static str>{
        let(_,area,ring)=Self::layout(width,height,bounds,kind,radius)?;
        let planes=if kind==RasterRefinement::Border{2}else{1};
        Ok(planes*area*size_of::<u16>()+ring*size_of::<u32>())
    }
    pub fn new(width:u32,height:u32,bounds:RasterSelectionBounds,kind:RasterRefinement,radius:u32)->Result<Self,&'static str>{
        let(window,area,capacity)=Self::layout(width,height,bounds,kind,radius)?;
        let(mut plane,mut ring,mut untouched)=(Vec::new(),Vec::new(),Vec::new());
        plane.try_reserve_exact(area).map_err(|_|"selection refinement reservation failed")?;
        ring.try_reserve_exact(capacity).map_err(|_|"selection refinement reservation failed")?;
        ring.resize(capacity,0);
        if kind==RasterRefinement::Border{untouched.try_reserve_exact(area).map_err(|_|"selection refinement reservation failed")?;}
        let radius=radius as usize;
        let reach=kind.reach(radius) as u64;
        let square=(radius*radius) as u64;
        let numerator=(2*reach+1)*square.saturating_sub(4*reach*(reach+1));
        let alpha=if kind==RasterRefinement::Feather{let denominator=2*(12*(reach+1)*(reach+1)-square);(numerator*65536+denominator/2)/denominator}else{0};
        Ok(Self{kind,radius,canvas_width:width as usize,canvas_height:height as usize,window,alpha,plane,ring,untouched,stage:0,pass:0,line:0,cursor:0,out:0,loaded:0,primed:0,head:0,held:0,sum:0,completed:0,write_bytes:0,work_units:0})
    }
    pub fn storage_capacity_bytes(&self)->usize{(self.plane.capacity()+self.untouched.capacity())*size_of::<u16>()+self.ring.capacity()*size_of::<u32>()}
    pub fn initialized_bytes(&self)->usize{(self.plane.len()+self.untouched.len())*size_of::<u16>()+self.ring.len()*size_of::<u32>()}
    pub fn last_write_bytes(&self)->usize{self.write_bytes}
    pub fn last_work_units(&self)->usize{self.work_units}
    fn area(&self)->usize{self.window.columns*self.window.rows}
    fn loads(&self)->usize{if self.kind==RasterRefinement::Border{2}else{1}}
    fn total(&self)->usize{self.area()*(self.kind.passes()+1+self.loads())}
    fn source_index(&self,index:usize)->usize{let(x,y)=self.window.position(index);y.clamp(0,self.canvas_height as isize-1) as usize*self.canvas_width+x.clamp(0,self.canvas_width as isize-1) as usize}
    fn target_index(&self,index:usize)->Option<usize>{let(x,y)=self.window.position(index);(x>=0&&y>=0&&(x as usize)<self.canvas_width&&(y as usize)<self.canvas_height).then(||y as usize*self.canvas_width+x as usize)}

    /// ⏱️ Performs at most `maximum_work` units on the same `coverage` buffer each call.
    pub fn advance(&mut self,coverage:&mut [u8],maximum_work:usize,continue_work:&mut dyn FnMut()->bool)->Result<PixelProgress,&'static str>{
        if coverage.len()!=self.canvas_width*self.canvas_height{return Err("selection coverage does not match the canvas");}
        self.write_bytes=0;self.work_units=0;
        while self.stage<3&&self.work_units<maximum_work&&continue_work(){
            match self.stage{
                0=>{let value=u16::from(coverage[self.source_index(self.cursor%self.area())])*257;if self.cursor<self.area(){self.plane.push(value);}else{self.untouched.push(value);}self.write_bytes+=2;self.cursor+=1;self.completed+=1;if self.cursor==self.loads()*self.area(){self.cursor=0;self.stage=if self.kind.passes()==0{2}else{1};}}
                1=>self.filter_unit(),
                _=>{if let Some(target)=self.target_index(self.cursor){let value=if self.kind==RasterRefinement::Border{self.untouched[self.cursor].saturating_sub(self.plane[self.cursor])}else{self.plane[self.cursor]};let value=self.kind.steepness(self.radius).map_or(value,|(num,den)|((i64::from(value)-32768)*num).div_euclid(den).saturating_add(32768).clamp(0,65535) as u16);coverage[target]=((u32::from(value)+128)/257) as u8;self.write_bytes+=1;}self.cursor+=1;self.completed+=1;if self.cursor==self.area(){self.stage=3;}}
            }
            self.work_units+=1;
        }
        Ok(PixelProgress{completed:self.completed,total:self.total(),done:self.stage==3})
    }

    fn filter_unit(&mut self){
        let(columns,rows)=(self.window.columns,self.window.rows);
        let vertical=if self.kind==RasterRefinement::Border{self.pass%2==1}else{self.pass>=self.kind.passes()/2};
        let(lines,length,stride,base)=if vertical{(columns,rows,columns,self.line)}else{(rows,columns,1,self.line*columns)};
        if matches!(self.kind,RasterRefinement::Feather|RasterRefinement::Smooth){self.box_unit(base,stride,length);}else{self.extreme_unit(base,stride,length);}
        if self.out==length{
            self.out=0;self.loaded=0;self.primed=0;self.head=0;self.held=0;self.sum=0;self.line+=1;
            if self.line==lines{self.line=0;self.pass+=1;if self.kind==RasterRefinement::Border&&self.pass==2{std::mem::swap(&mut self.plane,&mut self.untouched);}if self.pass==self.kind.passes(){self.stage=2;}}
        }
    }

    fn emit(&mut self,index:usize,value:u16){self.plane[index]=value;self.write_bytes+=2;self.out+=1;self.completed+=1;}

    fn extreme_unit(&mut self,base:usize,stride:usize,length:usize){
        let capacity=self.ring.len();
        if self.held>0&&((self.ring[self.head]>>16) as usize)+self.radius<self.out{self.head=(self.head+1)%capacity;self.held-=1;return;}
        if self.loaded<length&&self.loaded<=self.out+self.radius{
            let value=self.plane[base+self.loaded*stride];
            if self.held>0{
                let back=self.ring[(self.head+self.held-1)%capacity] as u16;
                if if self.kind==RasterRefinement::Grow||(self.kind==RasterRefinement::Border&&self.pass<2){back<=value}else{back>=value}{self.held-=1;return;}
            }
            self.ring[(self.head+self.held)%capacity]=((self.loaded as u32)<<16)|u32::from(value);self.held+=1;self.loaded+=1;return;
        }
        let value=self.ring[self.head] as u16;
        self.emit(base+self.out*stride,value);
    }

    fn box_unit(&mut self,base:usize,stride:usize,length:usize){
        let capacity=self.ring.len();
        let reach=self.kind.reach(self.radius);
        if self.loaded<=(self.out+reach+1).min(length-1){self.ring[self.loaded%capacity]=u32::from(self.plane[base+self.loaded*stride]);self.loaded+=1;return;}
        if self.primed<=2*reach{self.sum+=u64::from(self.ring[self.primed.saturating_sub(reach).min(length-1)%capacity]);self.primed+=1;return;}
        let sample=|index:usize|u64::from(self.ring[index.min(length-1)%capacity]);
        let(before,first,after)=(sample(self.out.saturating_sub(reach+1)),sample(self.out.saturating_sub(reach)),sample(self.out+reach+1));
        let denominator=((2*reach as u64+1)<<16)+2*self.alpha;
        let value=((self.sum<<16)+self.alpha*(before+after)+denominator/2)/denominator;
        self.sum=self.sum+after-first;
        self.emit(base+self.out*stride,value as u16);
    }
}

/// 🎨️ Extends `matched` with 255 for every pixel whose four channels all lie within `tolerance` of `reference`, wherever
/// it sits in the image. `pixels` is the whole RGBA image, or one RGBA sample for a layer of uniform colour.
pub fn advance_colour_range(pixels:&[u8],reference:[u8;4],tolerance:u8,count:usize,matched:&mut Vec<u8>,maximum_work:usize,continue_work:&mut dyn FnMut()->bool)->Result<PixelProgress,&'static str>{
    if pixels.len()!=4&&Some(pixels.len())!=count.checked_mul(4){return Err("colour range source does not match the canvas");}
    let mut work=0;
    while matched.len()<count&&work<maximum_work&&continue_work(){
        let offset=matched.len()*4%pixels.len();
        let within=pixels[offset..offset+4].iter().zip(reference).all(|(channel,wanted)|channel.abs_diff(wanted)<=tolerance);
        matched.push(if within{255}else{0});work+=1;
    }
    Ok(PixelProgress{completed:matched.len(),total:count,done:matched.len()==count})
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
