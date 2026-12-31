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

fn shadow_reach(offset: f64, blur: f64) -> f64 {
    ((offset + 3.0 * blur).ceil() + 1.0).max(0.0)
}

/// 🧭️ Measures the extra pixels on the left, top, right and bottom of the original content.
pub fn effect_outsets(effect: &CompositeEffect) -> [f64; 4] {
    let own = (3.0 * effect.blur).ceil();
    let Some(shadow) = effect.shadow else { return [own; 4]; };
    [-shadow.dx, -shadow.dy, shadow.dx, shadow.dy].map(|offset| own + shadow_reach(offset, shadow.blur))
}

/// 📏️ Pixels an effect paints beyond its content.
pub fn effect_spread(effect:&CompositeEffect)->f64{
    let own=(3.0*effect.blur).ceil();
    effect.shadow.map_or(own,|shadow|own+shadow_reach(shadow.dx.abs().max(shadow.dy.abs()),shadow.blur))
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
fn filter_line(target:&mut [[f64;4]],scratch:&mut [[f64;4]],start:usize,stride:usize,length:usize,pass:Pass){
    for (at,sample) in scratch.iter_mut().enumerate().take(length){*sample=target[start+at*stride];}
    match pass{
        Pass::Box{size,left}=>{
            let weight=1.0/size as f64;let mut sum=[0.0;4];
            for sample in scratch.iter().take((size-left).min(length)){for c in 0..4{sum[c]+=sample[c];}}
            for at in 0..length{
                target[start+at*stride]=sum.map(|value|value*weight);
                if at+size>=left&&at+size-left<length{let enter=scratch[at+size-left];for c in 0..4{sum[c]+=enter[c];}}
                if at>=left{let leave=scratch[at-left];for c in 0..4{sum[c]-=leave[c];}}
            }
        }
        Pass::Direct{weights,radius}=>for at in 0..length{
            let mut sum=[0.0;4];
            for (k,weight) in weights.iter().enumerate().take(radius*2+1){if at+k>=radius&&at+k-radius<length{let sample=scratch[at+k-radius];for c in 0..4{sum[c]+=sample[c]*weight;}}}
            target[start+at*stride]=sum;
        },
    }
}

/// 🧵️ Filters one image a line at a time; a line is the smallest resumable unit and the input pixels become the output.
#[derive(semio_framework_value::RetireOwned)]
pub struct EffectFilterJob{image:Option<RasterImage>,effect:CompositeEffect,content:Vec<[f64;4]>,shadow:Vec<[f64;4]>,scratch:Vec<[f64;4]>,stage:usize,step:usize,line:usize,completed:usize}
impl EffectFilterJob{
    pub fn new(image:RasterImage,effect:CompositeEffect)->Self{Self{image:Some(image),effect,content:Vec::new(),shadow:Vec::new(),scratch:Vec::new(),stage:0,step:0,line:0,completed:0}}
    pub fn done(&self)->bool{self.stage==6}
    pub fn completed(&self)->usize{self.completed}
    /// 🏁️ Takes the filtered image once the filter is done.
    pub fn take(&mut self)->Result<RasterImage,PixelEditError>{if !self.done(){return Err(PixelEditError::Incomplete);}self.image.take().ok_or(PixelEditError::Invalid("Filtered image already taken"))}
    fn extent(&self)->Result<(usize,usize),PixelEditError>{self.image.as_ref().map(|image|(image.width as usize,image.height as usize)).ok_or(PixelEditError::Invalid("Filter image absent"))}
    fn grow(buffer:&mut Vec<[f64;4]>,length:usize,work:&mut RetainedWorkLedger,alloc:&mut Option<usize>)->Result<bool,PixelEditError>{
        if buffer.capacity()<length&&!work.reserve_vec(buffer,length,alloc).map_err(PixelEditError::Invalid)?{return Ok(false);}
        if buffer.len()<length{let n=(length-buffer.len()).min(1024).min(work.remaining().maximum_copy_bytes/std::mem::size_of::<[f64;4]>()).max(1);if !work.copy_bytes(n*std::mem::size_of::<[f64;4]>()){return Ok(false);}buffer.resize(buffer.len()+n,[0.0;4]);return Ok(false);}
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
        let (width,height)=self.extent()?;let count=width*height;let shadow=self.effect.shadow;
        let deviation=shadow.map_or(0.0,|shadow|shadow.blur);
        if ![self.effect.blur,deviation].iter().all(|value|(0.0..=MAX_EFFECT_DEVIATION).contains(value)){return Err(PixelEditError::Invalid("Effect deviation exceeds limit"));}
        match self.stage{
            0=>{
                if !Self::grow(&mut self.content,count,work,alloc)?||!Self::grow(&mut self.shadow,if shadow.is_some(){count}else{0},work,alloc)?||!Self::grow(&mut self.scratch,width.max(height),work,alloc)?{return Ok(0);}
                self.stage=1;Ok(0)
            }
            1=>{
                let image=self.image.as_ref().ok_or(PixelEditError::Invalid("Filter image absent"))?;
                for x in 0..width{let at=self.line*width+x;let pixel=&image.pixels[at*4..at*4+4];let alpha=f64::from(pixel[3])/255.0;self.content[at]=[f64::from(pixel[0])/255.0*alpha,f64::from(pixel[1])/255.0*alpha,f64::from(pixel[2])/255.0*alpha,alpha];}
                self.next_line(height,2);self.completed+=width;Ok(width)
            }
            2|4=>{
                let (deviation,after)=if self.stage==2{(self.effect.blur,if shadow.is_some(){3}else{5})}else{(deviation,5)};
                let passes=pass_count(deviation);
                if self.step==passes*2{self.step=0;self.stage=after;return Ok(0);}
                let vertical=self.step>=passes;let pass=pass(deviation,self.step%passes);
                let (lines,length,stride,start)=if vertical{(width,height,width,self.line)}else{(height,width,1,self.line*width)};
                let target=if self.stage==2{&mut self.content}else{&mut self.shadow};
                filter_line(target,&mut self.scratch,start,stride,length,pass);
                self.line+=1;if self.line==lines{self.line=0;self.step+=1;}
                self.completed+=length;Ok(length)
            }
            3=>{
                let shadow=shadow.ok_or(PixelEditError::Invalid("Shadow absent"))?;
                let source=self.line as f64-shadow.dy;let top=source.floor();let fy=source-top;
                let content=&self.content;
                let alpha_at=|x:f64,y:f64|if x>=0.0&&x<width as f64&&y>=0.0&&y<height as f64{content[y as usize*width+x as usize][3]}else{0.0};
                for x in 0..width{
                    let from=x as f64-shadow.dx;let left=from.floor();let fx=from-left;
                    let alpha=((alpha_at(left,top)*(1.0-fx)+alpha_at(left+1.0,top)*fx)*(1.0-fy)+(alpha_at(left,top+1.0)*(1.0-fx)+alpha_at(left+1.0,top+1.0)*fx)*fy)*shadow.color[3];
                    self.shadow[self.line*width+x]=[shadow.color[0]*alpha,shadow.color[1]*alpha,shadow.color[2]*alpha,alpha];
                }
                self.next_line(height,4);self.completed+=width;Ok(width)
            }
            5=>{
                let image=self.image.as_mut().ok_or(PixelEditError::Invalid("Filter image absent"))?;
                for x in 0..width{
                    let at=self.line*width+x;let top=self.content[at];let under=if shadow.is_some(){1.0-top[3]}else{0.0};let cast=if shadow.is_some(){self.shadow[at]}else{[0.0;4]};
                    let alpha=top[3]+cast[3]*under;
                    let pixel=&mut image.pixels[at*4..at*4+4];
                    if alpha>0.0{for c in 0..3{pixel[c]=(((top[c]+cast[c]*under)/alpha).min(1.0)*255.0).round() as u8;}pixel[3]=(alpha.min(1.0)*255.0).round() as u8;}else{pixel.fill(0);}
                }
                self.next_line(height,6);self.completed+=width;Ok(width)
            }
            _=>Ok(0),
        }
    }
}
