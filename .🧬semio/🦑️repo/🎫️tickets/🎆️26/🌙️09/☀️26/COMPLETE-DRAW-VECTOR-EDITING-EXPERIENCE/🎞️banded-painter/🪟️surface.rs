//! 🪟️ One band composited layer by layer: a buffer per open group, one row per allocation, kept from band to band. It runs
//! the compositor's own blend on the same floating samples, so its bytes are those of a compositor holding every layer.
use super::{index_at,source_over,tiles,CompositeAffine,CompositeBlend};
use crate::{editing::PixelEditError,retirement::RasterSourceLease};
use semio_framework_value::work::RetainedWorkLedger;

type Row=Vec<[f64;4]>;
/// 🧱️ Each call does at most one row or grants at most one small block.
#[derive(semio_framework_value::RetireOwned)]
pub struct BandSurface{levels:Vec<Vec<Row>>,width:usize,rows:usize,row:usize,cleared:usize}
impl BandSurface{
    pub fn new(width:usize)->Self{Self{levels:Vec::new(),width,rows:0,row:0,cleared:0}}
    /// 🌱️ Readies the empty buffer of group level `level` for a band of `rows` rows; `true` once it is.
    pub fn enter(&mut self,level:usize,rows:usize,work:&mut RetainedWorkLedger,alloc:&mut Option<usize>)->Result<bool,PixelEditError>{
        if level==0{self.rows=rows;}
        if self.levels.capacity()<=level&&!work.reserve_vec(&mut self.levels,level+1,alloc).map_err(PixelEditError::Invalid)?{return Ok(false);}
        if self.levels.len()<=level{if !work.copy_bytes(std::mem::size_of::<Vec<Row>>()){return Ok(false);}self.levels.push(Vec::new());return Ok(false);}
        let width=self.width;let buffer=&mut self.levels[level];
        if buffer.capacity()<rows&&!work.reserve_vec(buffer,rows,alloc).map_err(PixelEditError::Invalid)?{return Ok(false);}
        if let Some(last)=buffer.last_mut(){
            if last.capacity()<width&&!work.reserve_vec(last,width,alloc).map_err(PixelEditError::Invalid)?{return Ok(false);}
            if last.len()<width{let n=(width-last.len()).min(1024).min(work.remaining().maximum_copy_bytes/32).max(1);if !work.copy_bytes(n*32){return Ok(false);}last.resize(last.len()+n,[0.0;4]);return Ok(false);}
        }
        if buffer.len()<rows{if !work.copy_bytes(std::mem::size_of::<Row>()){return Ok(false);}buffer.push(Vec::new());return Ok(false);}
        if self.cleared<rows{buffer[self.cleared].fill([0.0;4]);self.cleared+=1;return Ok(false);}
        self.cleared=0;Ok(true)
    }
    fn step_row(&mut self,rows:usize)->bool{self.row+=1;if self.row<rows{return false;}self.row=0;true}
    /// 🖌️ Draws one image onto level `level`, a row per call, sampling as the compositor does.
    pub fn draw(&mut self,level:usize,image:&RasterSourceLease,inverse:&CompositeAffine,origin:[f64;2],opacity:f64,blend:CompositeBlend)->Result<bool,PixelEditError>{
        let y=origin[1]+self.row as f64+0.5;let(width,height)=(image.width(),image.height());
        let(low,high)=tiles::row_span(inverse,origin[0],y,width,height,0,self.width);
        for(x,target)in(low..high).zip(&mut self.levels[level][self.row][low..high]){
            if let Some(at)=index_at(inverse,origin[0]+x as f64+0.5,y,width,height){
                let data=image.rgba(at).ok_or(PixelEditError::Invalid("Captured raster sample disappeared"))?;
                *target=source_over(*target,std::array::from_fn(|c|f64::from(data[c])/255.0),f64::from(data[3])/255.0*opacity,blend);
            }
        }
        Ok(self.step_row(self.rows))
    }
    /// 🧩️ Composites the closed group at `level` into the one below it, a row per call.
    pub fn merge(&mut self,level:usize,opacity:f64,blend:CompositeBlend)->bool{
        let(below,above)=self.levels.split_at_mut(level);
        for(back,front)in below[level-1][self.row].iter_mut().zip(&above[0][self.row]){*back=source_over(*back,[front[0],front[1],front[2]],front[3]*opacity,blend);}
        self.step_row(self.rows)
    }
    /// 🖨️ Writes the band as straight RGBA8 into `output`, which keeps its allocation from band to band.
    pub fn commit(&mut self,output:&mut Vec<u8>,work:&mut RetainedWorkLedger,alloc:&mut Option<usize>)->Result<bool,PixelEditError>{
        let length=self.width*self.rows*4;
        if output.capacity()<length&&!work.reserve_vec(output,length,alloc).map_err(PixelEditError::Invalid)?{return Ok(false);}
        if output.len()<length&&self.row==0{let n=(length-output.len()).min(4096);if !work.copy_bytes(n){return Ok(false);}output.resize(output.len()+n,0);return Ok(false);}
        let start=self.row*self.width*4;
        for(pixel,sample)in output[start..start+self.width*4].chunks_exact_mut(4).zip(&self.levels[0][self.row]){for c in 0..4{pixel[c]=(sample[c].clamp(0.0,1.0)*255.0).round() as u8;}}
        Ok(self.step_row(self.rows))
    }
}
