//! 🔎️ Prepared surface partitions support fixed original reads without decode maps or repaint sorting.
use super::{ResultField,SURFACE_ENERGY_BANDS,hex_to_rgb01};
use crate::results::ledger::{LedgerSource,LEDGER_MAGIC};
use semio_framework_tool_run::payload_stream::ToolRunPayloadView;
use semio_ui_locale::Locale;
use crate::editor_config::display_units::{Dimension, UnitSystem};

/// 🧱️ The renderer borrows complete original bytes through one bounded read interface.
pub trait EnergyResultSource{
 fn complete(&self)->bool;
 fn byte_len(&self)->usize;
 fn read_fixed<const N:usize>(&self,offset:usize)->Option<[u8;N]>;
}
impl EnergyResultSource for ToolRunPayloadView<'_>{
 fn complete(&self)->bool{ToolRunPayloadView::complete(self)}
 fn byte_len(&self)->usize{self.total_bytes()}
 fn read_fixed<const N:usize>(&self,offset:usize)->Option<[u8;N]>{ToolRunPayloadView::read_fixed(self,offset)}
}
impl<S:EnergyResultSource> EnergyResultSource for &S{fn complete(&self)->bool{(**self).complete()}fn byte_len(&self)->usize{(**self).byte_len()}fn read_fixed<const N:usize>(&self,offset:usize)->Option<[u8;N]>{(**self).read_fixed(offset)}}
/// 🏷️ The name of a result field.
pub fn field_label(field:ResultField,locale:Locale)->&'static str{(match locale{Locale::En=>["Conduction loss","Conduction gain","Solar transmitted","Solar absorbed"],Locale::De=>["Wärmeleitungsverlust","Wärmeleitungsgewinn","Solare Transmission","Solare Absorption"]})[column(field)]}
/// 📊️ Fixed header metadata is captured once; each painted face probes two prepared id partitions.
pub struct IndexedEnergyResults<S:EnergyResultSource>{source:S,counts:[usize;2],bounds:[[f64;2];4]}
fn column(field:ResultField)->usize{match field{ResultField::ConductionLoss=>0,ResultField::ConductionGain=>1,ResultField::SolarTransmitted=>2,ResultField::SolarAbsorbed=>3}}
impl<S:EnergyResultSource> IndexedEnergyResults<S>{
 pub fn new(source:S)->Option<Self>{
  if !source.complete(){return None;}let header=source.read_fixed::<12>(0)?;if &header[..4]!=b"ESF2"{return None;}let counts=[u32::from_le_bytes(header[4..8].try_into().ok()?)as usize,u32::from_le_bytes(header[8..12].try_into().ok()?)as usize];let count=counts[0].checked_add(counts[1])?;let end=76usize.checked_add(count.checked_mul(24)?)?;if source.byte_len()<end||source.byte_len()>end&&source.read_fixed::<4>(end)?!=LEDGER_MAGIC{return None;}let mut bounds=[[0.0;2];4];for (field,bound)in bounds.iter_mut().enumerate(){let bytes=source.read_fixed::<16>(12+field*16)?;*bound=[f64::from_le_bytes(bytes[..8].try_into().ok()?),f64::from_le_bytes(bytes[8..].try_into().ok()?)];if !bound[0].is_finite()||!bound[1].is_finite()||bound[0]>bound[1]{return None;}}Some(Self{source,counts,bounds})
 }
 pub fn bounds(&self,field:ResultField)->[f64;2]{self.bounds[column(field)]}
 /// 🧾️ Every published surface as `(id, [conduction loss, conduction gain, solar transmitted, solar absorbed])` in kWh.
 pub fn rows(&self)->impl Iterator<Item=(u32,[f32;4])>+'_{(0..self.counts[0]+self.counts[1]).filter_map(move|row|{let bytes=self.source.read_fixed::<20>(76+row*24)?;let id=u32::from_le_bytes(bytes[..4].try_into().ok()?);let value=|field:usize|bytes[4+field*4..8+field*4].try_into().map(f32::from_le_bytes).ok();Some((id,[value(0)?,value(1)?,value(2)?,value(3)?]))})}
 pub fn source(&self)->&S{&self.source}
 pub fn len(&self)->usize{self.counts[0]+self.counts[1]}
 pub fn row_of(&self,id:u32)->Option<usize>{
  let mut start=0;for count in self.counts{let mut low=0;let mut high=count;while low<high{let middle=low+(high-low)/2;let candidate=u32::from_le_bytes(self.source.read_fixed::<4>(76+(start+middle)*24)?);if candidate<id{low=middle+1;}else{high=middle;}}if low<count&&u32::from_le_bytes(self.source.read_fixed::<4>(76+(start+low)*24)?)==id{return Some(start+low);}start+=count;}None
 }
 pub fn color(&self,id:u32,field:ResultField)->Option<[f64;3]>{
  let band=self.source.read_fixed::<4>(76+self.row_of(id)?*24+20)?[column(field)]as usize;SURFACE_ENERGY_BANDS.get(band).map(|hex|hex_to_rgb01(hex))
 }
 pub fn caption(&self,field:ResultField,locale:Locale)->String{self.caption_in(field,UnitSystem::Si,locale)}
 /// 🏷️ The legend line in the chosen unit system.
 pub fn caption_in(&self,field:ResultField,system:UnitSystem,locale:Locale)->String{let[low,high]=self.bounds(field).map(|value|system.convert(Dimension::Energy,value));let format=|value:f64|{let text=format!("{value:.1}");match locale{Locale::En=>text,Locale::De=>text.replace('.',",")}};format!("{} · {} – {} {}",field_label(field,locale),format(low),format(high),system.symbol(Dimension::Energy))}
 pub fn scale_label(locale:Locale)->&'static str{match locale{Locale::En=>"Result scale, low to high",Locale::De=>"Ergebnisskala, niedrig bis hoch"}}
}

/// 📒️ The result ledger that follows the surface index in a publication, read through the same bounded reads.
pub struct PayloadLedger<S:EnergyResultSource>{source:S,start:usize}
impl<S:EnergyResultSource> PayloadLedger<S>{
 /// 🔍️ `None` unless the publication is complete and carries a ledger.
 pub fn new(source:S)->Option<Self>{
  if !source.complete(){return None;}let header=source.read_fixed::<12>(0)?;if &header[..4]!=b"ESF2"{return None;}let count=(u32::from_le_bytes(header[4..8].try_into().ok()?)as usize).checked_add(u32::from_le_bytes(header[8..12].try_into().ok()?)as usize)?;let start=76usize.checked_add(count.checked_mul(24)?)?;if source.read_fixed::<4>(start)?!=LEDGER_MAGIC{return None;}Some(Self{source,start})
 }
}
impl<S:EnergyResultSource> LedgerSource for PayloadLedger<S>{
 fn len(&self)->usize{self.source.byte_len()-self.start}
 fn read(&self,offset:usize,target:&mut[u8])->bool{
  if offset.checked_add(target.len()).is_none_or(|end|end>self.len()){return false;}let mut done=0;while done<target.len(){let position=self.start+offset+done;let rest=&mut target[done..];done+=if rest.len()>=16{let Some(bytes)=self.source.read_fixed::<16>(position)else{return false};rest[..16].copy_from_slice(&bytes);16}else if rest.len()>=4{let Some(bytes)=self.source.read_fixed::<4>(position)else{return false};rest[..4].copy_from_slice(&bytes);4}else{let Some(bytes)=self.source.read_fixed::<1>(position)else{return false};rest[0]=bytes[0];1};}true
 }
}

#[cfg(test)]#[path="🧪️tests/🦀️.rs"]mod tests;
