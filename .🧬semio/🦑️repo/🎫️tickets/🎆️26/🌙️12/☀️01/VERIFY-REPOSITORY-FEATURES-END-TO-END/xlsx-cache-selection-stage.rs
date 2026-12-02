//! 🧮 Bounded scalar cache-output selection after retained formula evaluation.
use super::XlsxCellValue;

/// 🔢 Values produced by the existing formula evaluator after cache normalization.
#[derive(Clone, Copy)]
pub enum ComputedCache<'a> { Number(f64), Text(&'a str), Boolean(bool), Error(&'a str) }

/// 🧮 Unresolved stability must already have been decided by retained dependency analysis.
#[derive(Clone, Copy)]
pub enum CacheEvaluation<'a> { Value(ComputedCache<'a>), Unresolved { unchanged: bool }, Unsupported }

/// 📤 `changed` controls whether a SetCell is constructed; incomplete requests calculation on load.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CacheSelection { pub changed: bool, pub incomplete: bool }

/// 🚦 Reports bounded comparison progress or the final decision.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CacheSelectionStatus { Progress, Complete(CacheSelection) }

/// 🧭 Retains only a byte offset and a fixed-size decimal fallback for missing shared strings.
#[derive(Default)]
pub struct CacheSelectionCursor { phase: u8, offset: usize, fallback: [u8; 21], start: usize, result: Option<CacheSelection> }

impl CacheSelectionCursor {
    fn complete(&mut self, changed: bool, incomplete: bool) -> (usize, CacheSelectionStatus) {
        let result=CacheSelection { changed, incomplete }; self.result=Some(result); (1, CacheSelectionStatus::Complete(result))
    }
    /// ⏭ Makes one selection or compares one UTF-8 byte; all input owners must stay unchanged.
    pub fn advance(&mut self, cached: Option<&XlsxCellValue>, evaluation: CacheEvaluation<'_>, shared: &[String], fuel: usize) -> (usize, CacheSelectionStatus) {
        use CacheEvaluation as E;
        use ComputedCache as C;
        if let Some(result)=self.result { return (0, CacheSelectionStatus::Complete(result)); }
        if fuel==0 { return (0, CacheSelectionStatus::Progress); }
        if self.phase==0 {
            match evaluation {
                E::Unresolved { unchanged: true } if cached.is_some() => return self.complete(false,false),
                E::Unresolved { .. } | E::Unsupported => return self.complete(cached.is_some(),true),
                E::Value(value) => match (cached,value) {
                    (Some(XlsxCellValue::Number(a)),C::Number(b)) => return self.complete(!((a-b).abs() <= 1e-12*a.abs().max(b.abs()).max(1.0)),false),
                    (Some(XlsxCellValue::Boolean(a)),C::Boolean(b)) => return self.complete(*a != b,false),
                    (Some(XlsxCellValue::InlineString(_)),C::Text(_)) | (Some(XlsxCellValue::Error(_)),C::Error(_)) => self.phase=1,
                    (Some(XlsxCellValue::SharedString(index)),C::Text(_)) => {
                        if shared.get(*index).is_none() {
                            let mut value=*index; let mut pos=self.fallback.len();
                            loop { pos-=1; self.fallback[pos]=b'0'+(value%10) as u8; value/=10; if value==0 { break; } }
                            pos-=1; self.fallback[pos]=b'#'; self.start=pos;
                        }
                        self.phase=1;
                    }
                    _ => return self.complete(true,false),
                },
            }
            return (1,CacheSelectionStatus::Progress);
        }
        let (left,right): (&[u8],&[u8]) = match (cached,evaluation) {
            (Some(XlsxCellValue::InlineString(a)),E::Value(C::Text(b))) | (Some(XlsxCellValue::Error(a)),E::Value(C::Error(b))) => (a.as_bytes(),b.as_bytes()),
            (Some(XlsxCellValue::SharedString(index)),E::Value(C::Text(b))) => (shared.get(*index).map_or(&self.fallback[self.start..], |s| s.as_bytes()),b.as_bytes()),
            _ => return self.complete(true,false),
        };
        if left.len()!=right.len() { return self.complete(true,false); }
        if self.offset==left.len() { return self.complete(false,false); }
        if left[self.offset]!=right[self.offset] { return self.complete(true,false); }
        self.offset+=1;
        (1,CacheSelectionStatus::Progress)
    }
}
