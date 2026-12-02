// Ticket-only prerequisite: event values are opaque, already-derived comparison bytes.
#[derive(Clone, Copy)] struct Witness<'a> { row:u32, col:u32, value:&'a [u8] }
#[derive(Clone, Copy)] struct Cell<'a> { row:u32, col:u32, group:Option<&'a [u8]>, value:&'a [u8], anchor:bool }
#[derive(Clone, Copy, Debug, PartialEq, Eq)] enum Status { Progress, Ready, Complete, Rejected(&'static str) }
#[derive(Default)] struct SharedMemberVerifier { phase:u8, cursor:usize, low:usize, high:usize, selected:usize, checked:bool }

impl SharedMemberVerifier {
    fn advance(&mut self, group:&[u8], witnesses:&[Witness<'_>], seen:&mut [bool], event:Option<&Cell<'_>>, grant:usize)->(usize,Status) {
        let mut used=0;
        if seen.len()<witnesses.len(){return (used,Status::Rejected("storage"))}
        while used<grant {
            match self.phase {
                0=>{
                    if self.cursor==witnesses.len(){self.cursor=0;self.phase=1;continue}
                    used+=1;
                    if self.cursor>0 && (witnesses[self.cursor-1].row,witnesses[self.cursor-1].col)>=(witnesses[self.cursor].row,witnesses[self.cursor].col){return (used,Status::Rejected("witness"))}
                    seen[self.cursor]=false;self.cursor+=1;
                },
                1=>{
                    let Some(cell)=event else {self.phase=5;self.cursor=0;used+=1;continue};
                    used+=1;
                    if cell.anchor || cell.group.is_none(){return (used,Status::Ready)}
                    self.cursor=0;self.checked=false;self.phase=2;
                },
                2=>{
                    let Some(cell)=event else {return (used,Status::Rejected("event"))};let Some(candidate)=cell.group else {return (used,Status::Rejected("event"))};
                    if !self.checked {self.checked=true;used+=1;if candidate.len()!=group.len(){self.phase=1;return (used,Status::Ready)}if used==grant{break}}
                    while self.cursor<group.len() && used<grant {let index=self.cursor;self.cursor+=1;used+=1;if group[index]!=candidate[index]{self.phase=1;return (used,Status::Ready)}}
                    if self.cursor<group.len(){break}
                    if cell.value.is_empty(){self.phase=1;return (used,Status::Ready)}
                    self.low=0;self.high=witnesses.len();self.phase=3;
                },
                3=>{
                    let Some(cell)=event else {return (used,Status::Rejected("event"))};if self.low==self.high{used+=1;return (used,Status::Rejected("unexpected"))}
                    let mid=self.low+(self.high-self.low)/2;used+=1;
                    match (witnesses[mid].row,witnesses[mid].col).cmp(&(cell.row,cell.col)) {
                        std::cmp::Ordering::Less=>self.low=mid+1,
                        std::cmp::Ordering::Greater=>self.high=mid,
                        std::cmp::Ordering::Equal=>{if seen[mid]{return (used,Status::Rejected("duplicate"))}self.selected=mid;self.cursor=0;self.checked=false;self.phase=4;},
                    }
                },
                4=>{
                    let Some(cell)=event else {return (used,Status::Rejected("event"))};let expected=witnesses[self.selected].value;
                    if !self.checked {self.checked=true;used+=1;if cell.value.len()!=expected.len(){return (used,Status::Rejected("value"))}if used==grant{break}}
                    while self.cursor<expected.len() && used<grant {let index=self.cursor;self.cursor+=1;used+=1;if cell.value[index]!=expected[index]{return (used,Status::Rejected("value"))}}
                    if self.cursor<expected.len(){break}
                    if used==grant{break} seen[self.selected]=true;used+=1;self.phase=1;return (used,Status::Ready);
                },
                5=>{if self.cursor==witnesses.len(){self.phase=6;return (used,Status::Complete)}used+=1;if !seen[self.cursor]{return (used,Status::Rejected("missing"))}self.cursor+=1;},
                6=>return (used,Status::Complete),
                _=>return (used,Status::Rejected("state")),
            }
        }
        (used,Status::Progress)
    }
}
