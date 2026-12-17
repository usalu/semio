/// 🔐️ Holds one immutable Pack slice for the full verification, replay and close lifetime.
pub struct BoundPackDocument<'a>{source:&'a[u8],range:(usize,usize),driver:RetainedDocumentDriver}
impl<'a> BoundPackDocument<'a>{
 /// 🌱️ Admits one exact schema-bound record source without copying its bytes.
 pub fn new(source:&'a[u8],schema:[u8;32],limits:PackLimits,maximum:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<Self,PackRefusal>{let range=(0,source.len());let driver=RetainedDocumentDriver::record_bound(source,range,schema,limits,maximum,effect)?;Ok(Self{source,range,driver})}
 /// ▶️ Advances only the immutably borrowed original source.
 pub fn one(&mut self,maximum:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<Token>,PackRefusal>{self.driver.one(self.source,self.range,maximum,effect)}
 /// 📏️ Quotes the underlying next bounded turn.
 pub fn normal_demands(&self)->Result<semio_framework_value::RetirementDemand,PackRefusal>{self.driver.normal_demands()}
 /// 📖️ Borrows verified catalog metadata for schema-specific token projection.
 pub fn driver(&self)->&RetainedDocumentDriver{&self.driver}
 /// 🔒️ Becomes true only at the verified bound record's complete replay.
 pub fn is_complete(&self)->bool{self.driver.bound_record_complete()}
 /// ♻️ Releases one paid portion of retained parser state.
 pub fn close_step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,PackRefusal>{self.driver.close_step(effect)}
 /// 🏁️ Confirms that all parser state has been retired.
 pub fn terminal_is_empty(&self)->bool{self.driver.terminal_is_empty()}
}
