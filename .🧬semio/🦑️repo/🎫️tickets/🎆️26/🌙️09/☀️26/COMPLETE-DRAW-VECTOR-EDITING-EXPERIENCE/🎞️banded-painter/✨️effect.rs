//! ✨️ Gaussian blur and drop shadow of one scope buffer, in pixel units, on premultiplied sRGB samples; deviations of two
//! pixels and more use the three box passes of <https://www.w3.org/TR/filter-effects-1/#feGaussianBlurElement>.
use crate::{editing::PixelEditError,RasterImage};
use semio_framework_value::work::RetainedWorkLedger;

/// 📏️ Largest deviation the filter admits, in pixels.
pub const MAX_EFFECT_DEVIATION:f64=4096.0;
/// 🌑️ A drop shadow in pixels; `blur` is its Gaussian standard deviation.
#[derive(Clone,Copy,Debug,PartialEq,semio_framework_value::RetireOwned)]
pub struct CompositeShadow{pub dx:f64,pub dy:f64,pub blur:f64,pub color:[f64;4]}
/// ✨️ A blur, then a shadow cast from the blurred result and painted under it.
#[derive(Clone,Copy,Debug,PartialEq,semio_framework_value::RetireOwned)]
pub struct CompositeEffect{pub blur:f64,pub shadow:Option<CompositeShadow>}

/// 📏️ Pixels an effect paints beyond its content.
pub fn effect_spread(effect:&CompositeEffect)->f64{
    let own=(3.0*effect.blur).ceil();
    effect.shadow.map_or(own,|shadow|own+(shadow.dx.abs().max(shadow.dy.abs())+3.0*shadow.blur).ceil()+1.0)
}

#[derive(Clone,Copy)]
enum Pass{Direct{weights:[f64;13],radius:usize},Box{size:usize,left:usize}}
fn pass_count(deviation:f64)->usize{if deviation<=0.0{0}else if deviation<2.0{1}else{3}}
fn pass(deviation:f64,index:usize)->Pass{
    if deviation<2.0{
        let radius=(3.0*deviation).ceil() as usize;let mut weights=[0.0;13];let mut sum=0.0;
        for (at,weight) in weights.iter_mut().enumerate().take(radius*2+1){let distance=at as f64-radius as f64;*weight=(-(distance*distance)/(2.0*deviation*deviation)).exp();sum+=*weight;}
        for weight in &mut weights{*weight/=sum;}
        return Pass::Direct{weights,radius};
    }
    let size=(deviation*3.0*(2.0*std::f64::consts::PI).sqrt()/4.0+0.5).floor() as usize;let half=size/2;
    if size%2==1{Pass::Box{size,left:half}}else{match index{0=>Pass::Box{size,left:half},1=>Pass::Box{size,left:half-1},_=>Pass::Box{size:size+1,left:half}}}
}
/// 🔢️ Premultiplied samples are integers of 255 × 255: box sums are exact, so a line's result does not depend on where its
/// buffer starts, and a sample takes eight bytes.
const UNIT:f64=65025.0;
type Sample=[u16;4];
fn filter_line(source:&[Sample],pass:Pass,mut write:impl FnMut(usize,Sample)){
    let length=source.len();
    match pass{
        Pass::Box{size,left}=>{
            let mut sum=[0u64;4];
            for sample in source.iter().take((size-left).min(length)){for c in 0..4{sum[c]+=u64::from(sample[c]);}}
            for at in 0..length{
                write(at,sum.map(|value|((2*value+size as u64)/(2*size as u64)) as u16));
                if at+size>=left&&at+size-left<length{let enter=source[at+size-left];for c in 0..4{sum[c]+=u64::from(enter[c]);}}
                if at>=left{let leave=source[at-left];for c in 0..4{sum[c]-=u64::from(leave[c]);}}
            }
        }
        Pass::Direct{weights,radius}=>for at in 0..length{
            let mut sum=[0.0;4];
            for (k,weight) in weights.iter().enumerate().take(radius*2+1){if at+k>=radius&&at+k-radius<length{let sample=source[at+k-radius];for c in 0..4{sum[c]+=f64::from(sample[c])*weight;}}}
            write(at,sum.map(|value|value.round() as u16));
        },
    }
}

/// 🧵️ Filters one image a line at a time; a line is the smallest resumable unit and the input pixels become the output.
#[derive(semio_framework_value::RetireOwned)]
pub struct EffectFilterJob{image:Option<RasterImage>,effect:CompositeEffect,content:Vec<Vec<Sample>>,shadow:Vec<Vec<Sample>>,scratch:Vec<Sample>,stage:usize,step:usize,line:usize,completed:usize}
impl EffectFilterJob{
    pub fn new(image:RasterImage,effect:CompositeEffect)->Self{Self{image:Some(image),effect,content:Vec::new(),shadow:Vec::new(),scratch:Vec::new(),stage:0,step:0,line:0,completed:0}}
    pub fn done(&self)->bool{self.stage==6}
    pub fn completed(&self)->usize{self.completed}
    /// 🏁️ Takes the filtered image once the filter is done.
    pub fn take(&mut self)->Result<RasterImage,PixelEditError>{if !self.done(){return Err(PixelEditError::Incomplete);}self.image.take().ok_or(PixelEditError::Invalid("Filtered image already taken"))}
    fn extent(&self)->Result<(usize,usize),PixelEditError>{self.image.as_ref().map(|image|(image.width as usize,image.height as usize)).ok_or(PixelEditError::Invalid("Filter image absent"))}
    fn grow(buffer:&mut Vec<Sample>,length:usize,work:&mut RetainedWorkLedger,alloc:&mut Option<usize>)->Result<bool,PixelEditError>{
        if buffer.capacity()<length&&!work.reserve_vec(buffer,length,alloc).map_err(PixelEditError::Invalid)?{return Ok(false);}
        if buffer.len()<length{let n=(length-buffer.len()).min(1024).min(work.remaining().maximum_copy_bytes/std::mem::size_of::<Sample>()).max(1);if !work.copy_bytes(n*std::mem::size_of::<Sample>()){return Ok(false);}buffer.resize(buffer.len()+n,[0;4]);return Ok(false);}
        Ok(true)
    }
    /// 🧱️ One row per allocation, so no backing grows past what a turn can grant or release.
    fn grow_rows(rows:&mut Vec<Vec<Sample>>,height:usize,width:usize,work:&mut RetainedWorkLedger,alloc:&mut Option<usize>)->Result<bool,PixelEditError>{
        if rows.capacity()<height&&!work.reserve_vec(rows,height,alloc).map_err(PixelEditError::Invalid)?{return Ok(false);}
        if let Some(last)=rows.last_mut(){if !Self::grow(last,width,work,alloc)?{return Ok(false);}}
        if rows.len()<height{if !work.copy_bytes(std::mem::size_of::<Vec<Sample>>()){return Ok(false);}rows.push(Vec::new());return Ok(false);}
        Ok(true)
    }
    fn next_line(&mut self,lines:usize,stage:usize){self.line+=1;if self.line==lines{self.line=0;self.stage=stage;}}
    /// ⏳️ Runs one bounded step and returns the pixels it covered; zero while buffers are still being granted.
    pub fn advance(&mut self,work:&mut RetainedWorkLedger,alloc:&mut Option<usize>)->Result<usize,PixelEditError>{
        let Some(root)=work.enter()else{return Ok(0);};let before=work.receipt();let result=self.step(work,alloc);
        if result.as_ref().is_ok_and(|covered|*covered>0)||work.receipt()!=before{work.note_source(root);}
        work.exit();result
    }
    fn step(&mut self,work:&mut RetainedWorkLedger,alloc:&mut Option<usize>)->Result<usize,PixelEditError>{
        let (width,height)=self.extent()?;let shadow=self.effect.shadow;
        let deviation=shadow.map_or(0.0,|shadow|shadow.blur);
        if ![self.effect.blur,deviation].iter().all(|value|(0.0..=MAX_EFFECT_DEVIATION).contains(value)){return Err(PixelEditError::Invalid("Effect deviation exceeds limit"));}
        match self.stage{
            0=>{
                if !Self::grow_rows(&mut self.content,height,width,work,alloc)?||!Self::grow_rows(&mut self.shadow,if shadow.is_some(){height}else{0},width,work,alloc)?||!Self::grow(&mut self.scratch,width.max(height),work,alloc)?{return Ok(0);}
                self.stage=1;Ok(0)
            }
            1=>{
                let image=self.image.as_ref().ok_or(PixelEditError::Invalid("Filter image absent"))?;
                for x in 0..width{let at=self.line*width+x;let pixel=&image.pixels[at*4..at*4+4];let alpha=u16::from(pixel[3]);self.content[self.line][x]=[u16::from(pixel[0])*alpha,u16::from(pixel[1])*alpha,u16::from(pixel[2])*alpha,alpha*255];}
                self.next_line(height,2);self.completed+=width;Ok(width)
            }
            2|4=>{
                let (deviation,after)=if self.stage==2{(self.effect.blur,if shadow.is_some(){3}else{5})}else{(deviation,5)};
                let passes=pass_count(deviation);
                if self.step==passes*2{self.step=0;self.stage=after;return Ok(0);}
                let vertical=self.step>=passes;let pass=pass(deviation,self.step%passes);
                let (lines,length)=if vertical{(width,height)}else{(height,width)};
                let line=self.line;let target=if self.stage==2{&mut self.content}else{&mut self.shadow};
                for at in 0..length{self.scratch[at]=if vertical{target[at][line]}else{target[line][at]};}
                filter_line(&self.scratch[..length],pass,|at,sample|if vertical{target[at][line]=sample;}else{target[line][at]=sample;});
                self.line+=1;if self.line==lines{self.line=0;self.step+=1;}
                self.completed+=length;Ok(length)
            }
            3=>{
                let shadow=shadow.ok_or(PixelEditError::Invalid("Shadow absent"))?;
                let(row_shift,column_shift)=((-shadow.dy).floor(),(-shadow.dx).floor());let(fy,fx)=(-shadow.dy-row_shift,-shadow.dx-column_shift);let top=self.line as f64+row_shift;
                let content=&self.content;
                let alpha_at=|x:f64,y:f64|if x>=0.0&&x<width as f64&&y>=0.0&&y<height as f64{f64::from(content[y as usize][x as usize][3])}else{0.0};
                for x in 0..width{
                    let left=x as f64+column_shift;
                    let alpha=((alpha_at(left,top)*(1.0-fx)+alpha_at(left+1.0,top)*fx)*(1.0-fy)+(alpha_at(left,top+1.0)*(1.0-fx)+alpha_at(left+1.0,top+1.0)*fx)*fy)*shadow.color[3];
                    self.shadow[self.line][x]=[(shadow.color[0]*alpha).round() as u16,(shadow.color[1]*alpha).round() as u16,(shadow.color[2]*alpha).round() as u16,alpha.round() as u16];
                }
                self.next_line(height,4);self.completed+=width;Ok(width)
            }
            5=>{
                let image=self.image.as_mut().ok_or(PixelEditError::Invalid("Filter image absent"))?;
                for x in 0..width{
                    let at=self.line*width+x;let top=self.content[self.line][x].map(f64::from);let under=if shadow.is_some(){1.0-top[3]/UNIT}else{0.0};let cast=if shadow.is_some(){self.shadow[self.line][x].map(f64::from)}else{[0.0;4]};
                    let alpha=top[3]+cast[3]*under;
                    let pixel=&mut image.pixels[at*4..at*4+4];
                    if alpha>0.0{for c in 0..3{pixel[c]=(((top[c]+cast[c]*under)/alpha).min(1.0)*255.0).round() as u8;}pixel[3]=((alpha/UNIT).min(1.0)*255.0).round() as u8;}else{pixel.fill(0);}
                }
                self.next_line(height,6);self.completed+=width;Ok(width)
            }
            _=>Ok(0),
        }
    }
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
