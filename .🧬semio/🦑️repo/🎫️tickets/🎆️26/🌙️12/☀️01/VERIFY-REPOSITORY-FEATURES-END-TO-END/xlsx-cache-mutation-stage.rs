//! ✍️ Constructs one owned scalar cache SetCell from pre-admitted storage.
use super::{cell_address, set_cell, XlsxCellValue, XlsxMutation};

/// 🔢 Owned normalized evaluator result metadata, with string bytes borrowed each turn.
#[derive(Clone, Copy)]
pub enum CacheKind { Number(f64), Boolean(bool), Text { bytes: usize }, Error { bytes: usize } }

/// 📏 Initial capacities and optional box needed before construction begins.
#[derive(Debug, PartialEq, Eq)]
pub struct CacheMutationDemand { pub expression_bytes: usize, pub text_bytes: usize, pub boxed_value_bytes: usize }

/// 🚦 Each progress turn copies at most one Unicode scalar (four UTF-8 bytes).
#[derive(Debug, PartialEq, Eq)]
pub enum CacheMutationStatus { Progress, NeedCopyBytes(usize), Ready, Taken }

/// 📦 Owns pre-admitted address and buffers until handoff or externally funded retirement.
pub struct CacheMutationCursor {
    address: Option<cell_address::XlsxCellAddress>,
    expression: String,
    text: String,
    cached: Option<Box<XlsxCellValue>>,
    kind: Option<CacheKind>,
    expression_bytes: usize,
    phase: u8,
}

impl CacheMutationCursor {
    /// 📏 Quotes logical string capacities and the separately owned value box.
    pub fn demand(expression_bytes: usize, kind: Option<CacheKind>) -> CacheMutationDemand {
        let text_bytes=match kind { Some(CacheKind::Text { bytes } | CacheKind::Error { bytes })=>bytes, _=>0 };
        CacheMutationDemand { expression_bytes, text_bytes, boxed_value_bytes: if kind.is_some() { std::mem::size_of::<XlsxCellValue>() } else { 0 } }
    }
    /// 🌱 Takes already funded, empty buffers, an empty value box and a post-bound cell address.
    pub fn new(address: cell_address::XlsxCellAddress, expression: String, text: String, cached: Option<Box<XlsxCellValue>>, expression_bytes: usize, kind: Option<CacheKind>) -> Result<Self, (Self, &'static str)> {
        let demand=Self::demand(expression_bytes,kind);
        let cursor=Self {address:Some(address),expression,text,cached,kind,expression_bytes,phase:0};
        if !cursor.expression.is_empty() || !cursor.text.is_empty() || cursor.expression.capacity()<demand.expression_bytes || cursor.text.capacity()<demand.text_bytes { return Err((cursor,"unfunded or nonempty output buffer")); }
        if demand.text_bytes==0 && cursor.text.capacity()!=0 { return Err((cursor,"unexpected text storage")); }
        if cursor.cached.is_some()!=kind.is_some() || cursor.cached.as_deref().is_some_and(|value| !matches!(value,XlsxCellValue::Empty)) { return Err((cursor,"unfunded cache value box")); }
        Ok(cursor)
    }
    /// ⏭ Copies one scalar from the same immutable formula or evaluated text on each turn.
    pub fn advance(&mut self, expression: &str, text: Option<&str>, fuel: usize, copy_bytes: usize) -> Result<(usize,usize,CacheMutationStatus), &'static str> {
        use CacheMutationStatus as S;
        if self.phase==3 { return Ok((0,0,S::Taken)); }
        if self.phase==2 { return Ok((0,0,S::Ready)); }
        if fuel==0 { return Ok((0,0,S::Progress)); }
        if expression.len()!=self.expression_bytes { return Err("formula input changed"); }
        let required_text=match self.kind { Some(CacheKind::Text {bytes} | CacheKind::Error {bytes})=>Some(bytes), _=>None };
        if text.map(str::len)!=required_text { return Err("cache input changed"); }
        if self.phase==0 {
            if self.expression.len()<expression.len() {
                let ch=expression.get(self.expression.len()..).and_then(|s|s.chars().next()).ok_or("formula input changed")?;
                let bytes=ch.len_utf8();
                if copy_bytes<bytes { return Ok((0,0,S::NeedCopyBytes(bytes))); }
                self.expression.push(ch);
                return Ok((1,bytes,S::Progress));
            }
            self.phase=1;
            return Ok((1,0,S::Progress));
        }
        if let Some(text)=text {
            if self.text.len()<text.len() {
                let ch=text.get(self.text.len()..).and_then(|s|s.chars().next()).ok_or("cache input changed")?;
                let bytes=ch.len_utf8();
                if copy_bytes<bytes { return Ok((0,0,S::NeedCopyBytes(bytes))); }
                self.text.push(ch);
                return Ok((1,bytes,S::Progress));
            }
        }
        self.phase=2;
        Ok((1,0,S::Ready))
    }
    /// ♻️ Returns every owned allocation for caller-funded cancellation retirement.
    pub fn into_parts(self) -> (Option<cell_address::XlsxCellAddress>, String, String, Option<Box<XlsxCellValue>>) {
        (self.address,self.expression,self.text,self.cached)
    }
    /// 📤 Transfers the genuine typed mutation without allocating or resolving an address.
    pub fn take_ready(&mut self) -> Option<XlsxMutation> {
        if self.phase!=2 { return None; }
        if let Some(value)=self.cached.as_mut() {
            **value=match self.kind? {
                CacheKind::Number(n)=>XlsxCellValue::Number(n),
                CacheKind::Boolean(b)=>XlsxCellValue::Boolean(b),
                CacheKind::Text {..}=>XlsxCellValue::InlineString(std::mem::take(&mut self.text)),
                CacheKind::Error {..}=>XlsxCellValue::Error(std::mem::take(&mut self.text)),
            };
        }
        let mutation=XlsxMutation::SetCell(set_cell::SetCell { address:self.address.take()?, value:XlsxCellValue::Formula { expr:std::mem::take(&mut self.expression), cached:self.cached.take() }, node:None });
        self.phase=3;
        Some(mutation)
    }
}
