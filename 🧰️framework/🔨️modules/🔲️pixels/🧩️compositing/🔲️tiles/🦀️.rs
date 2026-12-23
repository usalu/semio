//! 🔲️ Tile geometry, layer culling and incremental damage of the compositor: a change recomposites only the tiles its commands cover.
use super::*;

/// 📏️ Edge of one square composite tile in canvas pixels.
pub const COMPOSITE_TILE:usize=TILE;
/// 📏️ Pixels of one source or coverage run compared at once while looking for changed regions.
const COMPARE_RUN:u32=64;
/// 📏️ Runs compared by one damage step.
const COMPARE_RUNS:usize=64;

/// 🔳️ A half-open canvas pixel rectangle `[x0,y0,x1,y1]`.
pub type CompositeRect=[u32;4];
pub(super) const EMPTY:CompositeRect=[0;4];

pub(super) fn union(a:CompositeRect,b:CompositeRect)->CompositeRect{if a==EMPTY{b}else if b==EMPTY{a}else{[a[0].min(b[0]),a[1].min(b[1]),a[2].max(b[2]),a[3].max(b[3])]}}
pub(super) fn intersect(a:CompositeRect,b:CompositeRect)->CompositeRect{let out=[a[0].max(b[0]),a[1].max(b[1]),a[2].min(b[2]),a[3].min(b[3])];if out[0]<out[2]&&out[1]<out[3]{out}else{EMPTY}}
fn overlaps(a:CompositeRect,b:CompositeRect)->bool{intersect(a,b)!=EMPTY}

/// 🔢️ Number of tiles covering a canvas.
pub fn tile_count(width:u32,height:u32)->usize{(width as usize).div_ceil(COMPOSITE_TILE)*(height as usize).div_ceil(COMPOSITE_TILE)}
/// 🔳️ Canvas pixels of one row-major tile index.
pub fn tile_rect(index:u32,width:u32,height:u32)->CompositeRect{
    let edge=COMPOSITE_TILE as u32;let columns=width.div_ceil(edge).max(1);let x=index%columns*edge;let y=index/columns*edge;
    [x,y,x.saturating_add(edge).min(width),y.saturating_add(edge).min(height)]
}

/// 🗺️ Conservative canvas rectangle of the pixels whose centers can sample inside `source` through `inverse_map`.
pub(super) fn covered(inverse_map:&CompositeAffine,source:[f64;4],origin:[f64;2],width:u32,height:u32)->CompositeRect{
    let full=[0,0,width,height];
    let Ok(forward)=inverse(*inverse_map)else{return full};
    let mut bounds=[f64::INFINITY,f64::INFINITY,f64::NEG_INFINITY,f64::NEG_INFINITY];
    for(x,y) in [(source[0],source[1]),(source[2],source[1]),(source[0],source[3]),(source[2],source[3])]{
        let px=forward[0]*x+forward[2]*y+forward[4]-origin[0];let py=forward[1]*x+forward[3]*y+forward[5]-origin[1];
        if !(px.abs()<1e9&&py.abs()<1e9){return full;}
        bounds=[bounds[0].min(px),bounds[1].min(py),bounds[2].max(px),bounds[3].max(py)];
    }
    let low=|v:f64,limit:u32|(v-1.5).floor().clamp(0.0,f64::from(limit)) as u32;
    let high=|v:f64,limit:u32|(v+1.5).ceil().clamp(0.0,f64::from(limit)) as u32;
    intersect(full,[low(bounds[0],width),low(bounds[1],height),high(bounds[2],width),high(bounds[3],height)])
}
pub(super) fn mask_bounds(mask:&Option<Mask>,origin:[f64;2],width:u32,height:u32)->CompositeRect{
    match mask {Some(mask) if !mask.invert=>covered(&mask.inverse,[0.0,0.0,f64::from(mask.width),f64::from(mask.height)],origin,width,height),_=>[0,0,width,height]}
}

/// ↔️ Narrows the columns `from..to` of the row at world height `y` to those whose sample can fall inside the source.
pub(super) fn row_span(m:&CompositeAffine,origin_x:f64,y:f64,width:u32,height:u32,from:usize,to:usize)->(usize,usize){
    let(mut low,mut high)=(from,to);
    for(step,base,limit) in [(m[0],m[0]*(origin_x+0.5)+m[2]*y+m[4],f64::from(width)),(m[1],m[1]*(origin_x+0.5)+m[3]*y+m[5],f64::from(height))]{
        if step.abs()<1e-6 {if base< -1.0||base>limit+1.0{return(from,from);}continue;}
        let(a,b)=(-base/step,(limit-base)/step);
        low=low.max((a.min(b)-1.0).floor() as usize);high=high.min((a.max(b)+2.0).max(0.0).floor() as usize);
    }
    (low.min(to),high.max(low.min(to)))
}

/// ✂️ Selects the commands that can change a tile: covered by it, and for groups and adjustments only above content.
pub(super) fn cull(commands:&[Step],rect:CompositeRect,active:&mut Vec<u32>){
    active.clear();let mut filled=0_u64;
    for(at,step) in commands.iter().enumerate(){
        if !overlaps(step.bounds,rect){continue;}
        let bit=1_u64<<step.depth;
        match step.command {
            Command::Begin=>filled&=!bit,
            Command::Draw{..}=>filled|=bit,
            Command::End(_)=>{if filled&bit==0{continue;}filled|=bit>>1;}
            Command::Adjust{..}|Command::Effect{..}=>if filled&bit==0{continue;},
            Command::Commit=>{}
        }
        active.push(at as u32);
    }
}

/// 🧾️ The compiled commands of one composite, kept to find what a later composite changes.
#[derive(Clone,Debug)]
#[derive(semio_framework_value::RetireOwned)]
pub struct CompositePlan {steps:Vec<Step>,origin:[f64;2],width:u32,height:u32}
impl CompositePlan {
    pub fn origin(&self)->[f64;2]{self.origin}
    pub fn width(&self)->u32{self.width}
    pub fn height(&self)->u32{self.height}
    /// 🚚️ Where this picture's first pixel lands on a canvas at `origin`, when both sample the same world points.
    pub fn carry(&self,origin:[f64;2])->Option<[i64;2]>{
        let exact=|v:f64|v.abs()<1e9&&(v*256.0).fract()==0.0;
        let delta=[self.origin[0]-origin[0],self.origin[1]-origin[1]];
        (self.origin.iter().chain(&origin).all(|v|exact(*v))&&delta.iter().all(|v|v.fract()==0.0)).then(||[delta[0] as i64,delta[1] as i64])
    }
    fn placed(&self,rect:CompositeRect,offset:[i64;2],width:u32,height:u32)->CompositeRect{
        let put=|v:u32,by:i64,limit:u32|(i64::from(v)+by).clamp(0,i64::from(limit)) as u32;
        if rect==EMPTY{return EMPTY;}
        intersect([0,0,width,height],[put(rect[0],offset[0],width),put(rect[1],offset[1],height),put(rect[2],offset[0],width),put(rect[3],offset[1],height)])
    }
}

/// ♻️ What an incremental composite starts from: the plan of the shown picture, its tiles still unfinished, the visible world rectangle `[x0,y0,x1,y1]`, a reusable canvas and, when one image changed only inside a rectangle of its own pixels, that image's address with the rectangle.
#[derive(Debug,Default)]
#[derive(semio_framework_value::RetireOwned)]
pub struct CompositeRefresh {pub plan:Option<CompositePlan>,pub stale:Vec<u32>,pub view:Option<[f64;4]>,pub canvas:Vec<u8>,pub changed:Option<(usize,CompositeRect)>}

#[derive(Clone,Copy,Debug)]
#[derive(semio_framework_value::RetireOwned)]
pub(super) struct Compare {old:usize,new:usize,mask:bool,x:u32,y:u32}
#[derive(Debug,Default)]
#[derive(semio_framework_value::RetireOwned)]
pub(super) struct Damage {pub marks:Vec<u8>,old:usize,new:usize,compare:Option<Compare>,begun:bool}

fn style(step:&Step)->Option<&Style>{match &step.command{Command::Draw{style,..}|Command::Adjust{style,..}|Command::Effect{style,..}|Command::End(style)=>Some(style),Command::Begin|Command::Commit=>None}}
fn style_shape(a:&Style,b:&Style)->bool{
    a.opacity==b.opacity&&a.blend==b.blend&&a.atop==b.atop&&match(&a.mask,&b.mask){(None,None)=>true,(Some(a),Some(b))=>a.width==b.width&&a.height==b.height&&a.inverse==b.inverse&&a.invert==b.invert,_=>false}
}
fn same_coverage(a:&Step,b:&Step)->bool{match(style(a).and_then(|s|s.mask.as_ref()),style(b).and_then(|s|s.mask.as_ref())){(Some(a),Some(b))=>Arc::ptr_eq(&a.coverage.0,&b.coverage.0),_=>true}}
fn shape(a:&Step,b:&Step)->bool{
    a.depth==b.depth&&match(&a.command,&b.command){
        (Command::Begin,Command::Begin)|(Command::Commit,Command::Commit)=>true,
        (Command::Draw{image:a,inverse:ai,style:as_},Command::Draw{image:b,inverse:bi,style:bs})=>a.width()==b.width()&&a.height()==b.height()&&ai==bi&&style_shape(as_,bs),
        (Command::End(a),Command::End(b))=>style_shape(a,b),
        (Command::Adjust{slope:a,intercept:ai,style:as_},Command::Adjust{slope:b,intercept:bi,style:bs})=>a==b&&ai==bi&&style_shape(as_,bs),
        (Command::Effect{kernel:a,style:as_},Command::Effect{kernel:b,style:bs})=>a==b&&style_shape(as_,bs),
        _=>false,
    }
}
fn same(a:&Step,b:&Step)->bool{
    shape(a,b)&&same_coverage(a,b)&&match(&a.command,&b.command){(Command::Draw{image:a,..},Command::Draw{image:b,..})=>a.same_owner(b),_=>true}
}
fn mark(marks:&mut [u8],rect:CompositeRect,width:u32){
    if rect==EMPTY{return;}
    let edge=COMPOSITE_TILE as u32;let columns=width.div_ceil(edge);
    for row in rect[1]/edge..=(rect[3]-1)/edge{for column in rect[0]/edge..=(rect[2]-1)/edge{if let Some(mark)=marks.get_mut((row*columns+column) as usize){*mark=1;}}}
}

impl CompositeJob {
    /// ♻️ Turns a fresh job into an incremental one that composites only what differs from the shown picture, visible tiles first.
    pub fn refresh(&mut self,mut refresh:CompositeRefresh){
        if self.phase!="validating"||self.banded{return;}
        let canvas=std::mem::take(&mut refresh.canvas);
        if canvas.len()==self.count*4{if let Some(candidate)=self.candidate.as_mut(){candidate.pixels=canvas;}}
        self.view=refresh.view;self.refresh=Some(refresh);
    }
    /// 🧾️ Copies the compiled commands for the next incremental composite; meaningful once tiles are being composited.
    pub fn plan(&self)->CompositePlan{let(origin,width,height)=self.geometry();CompositePlan{steps:self.commands.clone(),origin,width,height}}
    /// 📐️ World origin, width and height of the canvas.
    pub fn geometry(&self)->([f64;2],u32,u32){(self.origin,self.width as u32,(self.count/self.width.max(1)) as u32)}
    /// 🔢️ Tiles this job composites, known once compositing started.
    pub fn tiles(&self)->usize{self.selection.as_ref().map_or_else(||tile_count(self.width as u32,(self.count/self.width.max(1)) as u32),Vec::len)}
    /// ✅️ Tiles whose pixels in [`CompositeJob::canvas`] are final, in [`CompositeJob::tile`] order.
    pub fn finished_tiles(&self)->usize{self.tile_at}
    pub fn tile(&self,at:usize)->u32{self.selection.as_ref().map_or(at as u32,|tiles|tiles[at])}
    /// 🖼️ Whether tile selection is settled, so tile order and counts are meaningful.
    pub fn tiling(&self)->bool{matches!(self.phase,"compositing"|"band"|"publication"|"complete")}
    /// 🖼️ The canvas being written; only finished tiles carry this composite's pixels.
    pub fn canvas(&self)->&[u8]{self.candidate.as_ref().map_or(&[],|image|&image.pixels)}
    /// ♻️ Hands the canvas of an abandoned job to its successor.
    pub fn take_canvas(&mut self)->Vec<u8>{self.cancelled=true;self.candidate.take().map_or_else(Vec::new,|image|image.pixels)}
    /// 🔭️ Reorders the tiles not yet started so those in the visible world rectangle come first.
    pub fn prioritize(&mut self,view:[f64;4]){
        self.view=Some(view);
        if self.phase!="compositing"{return;}
        let from=self.tile_at+1;
        if let Some(tiles)=self.selection.as_mut(){if from<tiles.len(){order(&mut tiles[from..],view,self.origin,self.width as u32,(self.count/self.width) as u32);}}
    }
    pub(super) fn damage_step(&mut self)->Result<(),PixelEditError>{
        let(width,height)=(self.width as u32,(self.count/self.width) as u32);
        let Some(refresh)=self.refresh.as_ref()else{return Err(PixelEditError::Invalid("Refresh state disappeared"))};
        let positional=self.commands.iter().any(|step|matches!(&step.command,Command::Effect{kernel,..} if kernel.positional()));
        let carried=refresh.plan.as_ref().and_then(|plan|plan.carry(self.origin).filter(|offset|!positional||*offset==[0;2]).map(|offset|(plan,offset)));
        let changed_within=refresh.changed;
        let damage=&mut self.damage;
        let Some((plan,offset))=carried else{damage.marks.resize(tile_count(width,height),1);return self.select(width,height);};
        if !damage.begun{
            damage.marks.resize(tile_count(width,height),0);damage.begun=true;
            for &tile in &refresh.stale{mark(&mut damage.marks,plan.placed(tile_rect(tile,plan.width,plan.height),offset,width,height),width);}
            let old=plan.placed([0,0,plan.width,plan.height],offset,width,height);
            for(tile,marked) in damage.marks.iter_mut().enumerate(){let rect=tile_rect(tile as u32,width,height);if intersect(rect,old)!=rect{*marked=1;}}
            return Ok(());
        }
        let(old,new)=(&plan.steps,&self.commands);
        let placed=|step:&Step|plan.placed(step.bounds,offset,width,height);
        if let Some(mut at)=damage.compare{
            let(a,b)=(&old[at.old],&new[at.new]);let clip=union(placed(a),b.bounds);
            let masks=(style(a).and_then(|s|s.mask.as_ref()),style(b).and_then(|s|s.mask.as_ref()));
            let(columns,rows,map)=match(at.mask,&b.command,masks.1){
                (false,Command::Draw{image,inverse,..},_)=>(image.width(),image.height(),*inverse),
                (true,_,Some(mask))=>(mask.width,mask.height,mask.inverse),
                _=>return Err(PixelEditError::Invalid("Compared commands disappeared")),
            };
            let bounds=match(&b.command,changed_within){
                (Command::Draw{image:RasterSourceLease::Contiguous(image),..},Some((owner,rect))) if !at.mask&&Arc::as_ptr(&image.0) as usize==owner&&rect[0]<rect[2].min(columns)&&rect[1]<rect[3].min(rows)=>[rect[0],rect[1],rect[2].min(columns),rect[3].min(rows)],
                _=>[0,0,columns,rows],
            };
            if at.y<bounds[1]{at.y=bounds[1];}
            for _ in 0..COMPARE_RUNS{
                if at.y>=bounds[3]{break;}
                at.x=at.x.max(bounds[0]);let end=(at.x+COMPARE_RUN).min(bounds[2]);let(from,to)=((at.y*columns+at.x) as usize,(at.y*columns+end) as usize);
                let changed=match(at.mask,&a.command,&b.command,masks){
                    (false,Command::Draw{image:a,..},Command::Draw{image:b,..},_)=>match(a,b){
                        (RasterSourceLease::Contiguous(a),RasterSourceLease::Contiguous(b))=>a.pixels.get(from*4..to*4)!=b.pixels.get(from*4..to*4),
                        _=>(from..to).any(|index|a.rgba(index)!=b.rgba(index)),
                    },
                    (true,_,_,(Some(a),Some(b)))=>a.coverage.get(from..to)!=b.coverage.get(from..to),
                    _=>true,
                };
                if changed{mark(&mut damage.marks,intersect(clip,covered(&map,[f64::from(at.x),f64::from(at.y),f64::from(end),f64::from(at.y+1)],self.origin,width,height)),width);}
                at.x=end;if at.x==bounds[2]{at.x=0;at.y+=1;}
            }
            damage.compare=if at.y<bounds[3]{Some(at)}else if !at.mask&&!same_coverage(a,b){Some(Compare{mask:true,x:0,y:0,..at})}else{None};
            return Ok(());
        }
        let(i,j)=(damage.old,damage.new);
        match(old.get(i),new.get(j)){
            (None,None)=>return self.select(width,height),
            (Some(a),None)=>{mark(&mut damage.marks,placed(a),width);damage.old+=1;}
            (None,Some(b))=>{mark(&mut damage.marks,b.bounds,width);damage.new+=1;}
            (Some(a),Some(b))=>{
                if same(a,b){damage.old+=1;damage.new+=1;return Ok(());}
                let inserted=new[j..].iter().position(|step|same(a,step));let removed=old[i..].iter().position(|step|same(step,b));
                match(inserted,removed){
                    (_,Some(removed)) if inserted.is_none_or(|inserted|removed<=inserted)=>{mark(&mut damage.marks,placed(a),width);damage.old+=1;}
                    (Some(_),_)=>{mark(&mut damage.marks,b.bounds,width);damage.new+=1;}
                    _=>{
                        if shape(a,b){
                            let pixels=matches!((&a.command,&b.command),(Command::Draw{image:a,..},Command::Draw{image:b,..}) if !a.same_owner(b));
                            damage.compare=Some(Compare{old:i,new:j,mask:!pixels,x:0,y:0});
                        }else{mark(&mut damage.marks,placed(a),width);mark(&mut damage.marks,b.bounds,width);}
                        damage.old+=1;damage.new+=1;
                    }
                }
            }
        }
        Ok(())
    }
    fn select(&mut self,width:u32,height:u32)->Result<(),PixelEditError>{
        let Some(tiles)=self.selection.as_mut()else{return Err(PixelEditError::Invalid("Tile selection disappeared"))};
        for(tile,_) in self.damage.marks.iter().enumerate().filter(|(_,marked)|**marked!=0){tiles.push(tile as u32);}
        if let Some(view)=self.view{order(tiles,view,self.origin,width,height);}
        self.phase="measuring";Ok(())
    }
}

/// 🔭️ Visible tiles first, each group from the view center outwards.
fn order(tiles:&mut [u32],view:[f64;4],origin:[f64;2],width:u32,height:u32){
    let local=[view[0]-origin[0],view[1]-origin[1],view[2]-origin[0],view[3]-origin[1]];
    let center=[(local[0]+local[2])/2.0,(local[1]+local[3])/2.0];
    let key=|tile:u32|{
        let r=tile_rect(tile,width,height).map(f64::from);
        let hidden=!(r[0]<local[2]&&r[2]>local[0]&&r[1]<local[3]&&r[3]>local[1]);
        let(dx,dy)=((r[0]+r[2])/2.0-center[0],(r[1]+r[3])/2.0-center[1]);
        (hidden,dx*dx+dy*dy)
    };
    tiles.sort_unstable_by(|a,b|{let(a_key,b_key)=(key(*a),key(*b));a_key.0.cmp(&b_key.0).then(a_key.1.total_cmp(&b_key.1)).then(a.cmp(b))});
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
