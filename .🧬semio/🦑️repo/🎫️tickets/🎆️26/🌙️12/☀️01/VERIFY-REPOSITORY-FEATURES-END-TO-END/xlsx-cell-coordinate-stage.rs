//! 📍 One-unit physical cell lookup within an already validated worksheet.
use super::{XmlNode,XLSX_MAX_COLUMN,XLSX_MAX_ROW};
use super::worksheet_cells::{WorksheetCellCursor,WorksheetCellPosition,WorksheetCellStatus};

/// 🚦 The result is a physical path, not a revision-bound or Store-authorized address.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) enum CellTargetStatus { Progress, Found(WorksheetCellPosition), Missing }

/// 🧭 Retains only source positions while the caller owns the same validated worksheet.
#[derive(Default)]
pub(super) struct CellTargetCursor { scan:WorksheetCellCursor, result:Option<CellTargetStatus> }

impl CellTargetCursor {
    /// 🔎 Locates the first physical cell with the given logical coordinates.
    pub fn advance(&mut self,root:&XmlNode,row:u32,col:u32,fuel:usize)->Result<(usize,CellTargetStatus),String> {
        use CellTargetStatus as S;
        if let Some(result)=self.result {return Ok((0,result));}
        if fuel==0 {return Ok((0,S::Progress));}
        if row==0 || row>XLSX_MAX_ROW || col>XLSX_MAX_COLUMN {return Err("cell coordinates are outside the worksheet".into());}
        let (work,status)=self.scan.advance(root,1)?;
        match status {
            WorksheetCellStatus::Cell(position) if position.row==row && position.col==col=>{let result=S::Found(position);self.result=Some(result);Ok((work,result))},
            WorksheetCellStatus::Complete=>{let result=S::Missing;self.result=Some(result);Ok((work,result))},
            _=>Ok((work,S::Progress)),
        }
    }
    /// 🏷 Borrows the worksheet namespace proven by the underlying scanner.
    pub fn namespace<'a>(&self,root:&'a XmlNode)->Option<&'a str>{self.scan.namespace(root)}
}
