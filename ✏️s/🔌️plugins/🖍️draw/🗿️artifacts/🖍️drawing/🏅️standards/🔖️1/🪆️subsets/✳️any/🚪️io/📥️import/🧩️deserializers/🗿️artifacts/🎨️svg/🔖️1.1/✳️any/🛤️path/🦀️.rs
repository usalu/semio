//! 🛤️ Normalize the first-party SVG parser's commands to editable Draw geometry.
use semio_s_artifact_draw_drawing_model::PathSegment;
use semio_s_artifact_stdio_svg::standards::v1_1::subsets::base::schema::snapshot::{PathCommand};
use semio_s_artifact_stdio_svg::standards::v1_1::subsets::base::io::text::snapshot::{parse_path_data};

pub fn parse_editable_svg_path(source:&str)->Result<Vec<PathSegment>,String> {
    let commands=parse_path_data(source)?;
    editable_svg_path_commands(&commands)
}

/// 🛤️ Normalizes already decoded native commands without reconstructing SVG path text.
pub fn editable_svg_path_commands(commands:&[PathCommand])->Result<Vec<PathSegment>,String> {
    let mut cursor=EditableSvgPathCursor::new(commands.to_vec());
    cursor.advance(usize::MAX)?;
    cursor.finish()
}

#[derive(Clone,Copy,PartialEq,Eq)]
enum CursorStatus {Active,Cancelled,Failed,Finished}

/// 🧵️ Converts decoded SVG commands in bounded turns without exposing partial geometry.
pub struct EditableSvgPathCursor {commands:std::vec::IntoIter<PathCommand>,segments:Vec<PathSegment>,current:[f64;2],start:[f64;2],cubic:Option<[f64;2]>,quad:Option<[f64;2]>,closed:bool,status:CursorStatus}

impl EditableSvgPathCursor {
    pub fn new(commands:Vec<PathCommand>)->Self {
        let segments=Vec::with_capacity(commands.len());
        Self {commands:commands.into_iter(),segments,current:[0.0;2],start:[0.0;2],cubic:None,quad:None,closed:false,status:CursorStatus::Active}
    }
    /// ⏭️ Converts at most `budget` commands; `true` once all are converted.
    pub fn advance(&mut self,budget:usize)->Result<bool,String> {
        if self.status!=CursorStatus::Active||budget==0 {return Err("SVG path cursor is not available".into());}
        for _ in 0..budget {
            let Some(command)=self.commands.next() else {break;};
            if let Err(error)=self.push(command) {self.status=CursorStatus::Failed;return Err(error);}
        }
        Ok(self.commands.len()==0)
    }
    fn push(&mut self,command:PathCommand)->Result<(),String> {
        if self.segments.is_empty()&&!matches!(command,PathCommand::MoveTo {..}) {return Err("drawing.import.svg-path-must-start-with-a-move".into());}
        if self.closed && !matches!(command,PathCommand::MoveTo {..}) {self.segments.push(PathSegment::Move {to:self.current});}
        let current=self.current;
        let point=|x,y,relative|if relative {[current[0]+x,current[1]+y]} else {[x,y]};
        let (mut next_cubic,mut next_quad)=(None,None);
        let segment=match command {
            PathCommand::MoveTo {x,y,relative}=>PathSegment::Move {to:point(x,y,relative)},
            PathCommand::LineTo {x,y,relative}=>PathSegment::Line {to:point(x,y,relative)},
            PathCommand::HorizontalLineTo {x,relative}=>PathSegment::Line {to:[x+if relative {current[0]} else {0.0},current[1]]},
            PathCommand::VerticalLineTo {y,relative}=>PathSegment::Line {to:[current[0],y+if relative {current[1]} else {0.0}]},
            PathCommand::CurveTo {x1,y1,x2,y2,x,y,relative}=>{let ctrl2=point(x2,y2,relative);next_cubic=Some(ctrl2);PathSegment::Cubic {ctrl1:point(x1,y1,relative),ctrl2,to:point(x,y,relative)}},
            PathCommand::SmoothCurveTo {x2,y2,x,y,relative}=>{let ctrl2=point(x2,y2,relative);next_cubic=Some(ctrl2);PathSegment::Cubic {ctrl1:self.cubic.map(|last|[2.0*current[0]-last[0],2.0*current[1]-last[1]]).unwrap_or(current),ctrl2,to:point(x,y,relative)}},
            PathCommand::QuadraticCurveTo {x1,y1,x,y,relative}=>{let ctrl=point(x1,y1,relative);next_quad=Some(ctrl);PathSegment::Quad {ctrl,to:point(x,y,relative)}},
            PathCommand::SmoothQuadraticCurveTo {x,y,relative}=>{let ctrl=self.quad.map(|last|[2.0*current[0]-last[0],2.0*current[1]-last[1]]).unwrap_or(current);next_quad=Some(ctrl);PathSegment::Quad {ctrl,to:point(x,y,relative)}},
            PathCommand::Arc {rx,ry,x_axis_rotation,large_arc,sweep,x,y,relative}=>{if rx<0.0 || ry<0.0 {return Err("drawing.import.negative-svg-arc-radius".into());}PathSegment::Arc {rx,ry,rotation:x_axis_rotation,large_arc,sweep,to:point(x,y,relative)}},
            PathCommand::ClosePath=>PathSegment::Close,
        };
        if !semio_s_artifact_draw_drawing_model::valid_path_segment(&segment) {return Err("drawing.import.nonfinite-svg-path-geometry".into());}
        self.current=match segment {PathSegment::Move {to}|PathSegment::Line {to}|PathSegment::Cubic {to,..}|PathSegment::Quad {to,..}|PathSegment::Arc {to,..}=>to,PathSegment::Close=>self.start};
        if matches!(segment,PathSegment::Move {..}) {self.start=self.current;}
        self.closed=matches!(segment,PathSegment::Close);self.cubic=next_cubic;self.quad=next_quad;self.segments.push(segment);
        Ok(())
    }
    pub fn cancel(&mut self) {if self.status==CursorStatus::Active {self.status=CursorStatus::Cancelled;}}
    /// 🧹️ Releases at most `budget` converted segments of a cancelled or failed cursor; `true` once none is left.
    pub fn retire(&mut self,budget:usize)->Result<bool,String> {
        if budget==0||!matches!(self.status,CursorStatus::Cancelled|CursorStatus::Failed) {return Err("SVG path cursor is not retiring".into());}
        self.segments.truncate(self.segments.len().saturating_sub(budget));
        Ok(self.segments.is_empty())
    }
    pub fn finish(&mut self)->Result<Vec<PathSegment>,String> {
        if self.status!=CursorStatus::Active||self.commands.len()!=0 {return Err("SVG path cursor is incomplete".into());}
        self.status=CursorStatus::Finished;
        Ok(std::mem::take(&mut self.segments))
    }
}

#[cfg(test)]
#[path="🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

#[cfg(test)]
#[path="🧪️tests/🔬️unit/🧵️cursor.rs"]
mod cursor_tests;
