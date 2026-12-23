//! 📮️ Which sent edits the host still knows whole, so that one the guest lists as `failed`, or whose dispatch was turned
//! down, is sent once more under the same press id, and how many strokes are lost for good: failed and not resendable, refused after being sent again, not
//! dispatchable, or unknown to be contained when the guest session changed.
//!
//! @see `📌️held-previews`
use super::{PaintEditCommand,STROKE_POINT_CAP};
use super::held_previews::Presses;
use std::collections::VecDeque;

/// 🧠️ The edits remembered for sending again; the oldest are forgotten.
const REMEMBERED_EDITS:usize=64;

/// 🎨️ The session style an edit was painted with; the edit itself does not carry it.
pub(crate) type Style=(super::PaintTarget,u32,u32,[u8;4],u32,u8);

/// 🔂️ Where an edit stands on its way to a second dispatch.
#[derive(Clone,Copy,PartialEq)]
enum Resent{No,Queued,Yes}

struct Sent{command:PaintEditCommand,style:Style,whole:bool,resent:Resent}

#[derive(Default)]
pub(crate) struct Resends{sent:VecDeque<Sent>,pub(crate) queue:VecDeque<PaintEditCommand>,pub(crate) lost:usize,session:Option<String>}

impl Resends{
    /// 📤️ Remembers a dispatched edit, joining the ticks and the commit of a streamed stroke into one whole stroke.
    pub(crate) fn sent(&mut self,edit:&PaintEditCommand,style:Style){
        let at=self.sent.iter().position(|sent|sent.command.press==edit.press);
        match (edit.phase,at){
            (Some("abort"),Some(at))=>{self.sent.remove(at);}
            (Some("abort"),None)=>{}
            (None,Some(at))=>{if self.sent[at].resent==Resent::Queued{self.sent[at].resent=Resent::Yes;}}
            (phase,Some(at))=>{
                let sent=&mut self.sent[at];
                sent.whole&=sent.command.points.len()+edit.points.len()<=STROKE_POINT_CAP;
                if sent.whole{sent.command.points.extend_from_slice(&edit.points);}
                if phase==Some("commit"){sent.command.phase=None;}
            }
            (phase,None)=>{
                let mut command=edit.clone();
                if phase==Some("commit"){command.phase=None;}
                self.sent.push_back(Sent{command,style,whole:phase!=Some("commit"),resent:Resent::No});
                if self.sent.len()>REMEMBERED_EDITS{self.sent.pop_front();}
            }
        }
    }

    /// 🔄️ Notes the guest session of a publication; `true` when it is another one than before.
    pub(crate) fn restarted(&mut self,session:Option<String>)->bool{
        let Some(session)=session else{return false};
        let changed=self.session.as_ref().is_some_and(|previous|*previous!=session);
        if changed{self.sent.clear();self.queue.clear();}
        self.session=Some(session);
        changed
    }

    /// 🧾️ Takes what a publication says about the sent presses: queues each newly `failed` one that can be sent again as
    /// it was, and returns those that cannot and are lost.
    pub(crate) fn observe(&mut self,presses:&Presses,style:Style)->Vec<String>{
        let mut gone=Vec::new();
        for ledger in presses.values(){
            for press in &ledger.failed{
                let Some(at)=self.sent.iter().position(|sent|sent.command.press==*press&&sent.resent==Resent::No) else{continue};
                if self.again(at,style){gone.push(press.clone());}
            }
            for (list,refused) in [(&ledger.refused,true),(&ledger.applied,false),(&ledger.withdrawn,false)]{
                for press in list{
                    let Some(at)=self.sent.iter().position(|sent|sent.command.press==*press) else{continue};
                    if self.sent.remove(at).is_some_and(|sent|refused&&sent.resent!=Resent::No){self.lost+=1;}
                }
            }
        }
        gone
    }

    /// 📮️ Queues the edit at `at` once more as it was; `true` when that cannot be done and it is lost.
    fn again(&mut self,at:usize,style:Style)->bool{
        let sent=&mut self.sent[at];
        if sent.whole&&sent.command.phase.is_none()&&sent.style==style{
            sent.resent=Resent::Queued;
            self.queue.push_back(sent.command.clone());
            return false;
        }
        self.sent.remove(at);
        self.lost+=1;
        true
    }

    /// 📵️ Takes a turned down dispatch of `press`: the first one queues it again, one of the second dispatch loses it.
    /// `true` when it is lost; another host's press changes nothing.
    pub(crate) fn rejected(&mut self,press:&str,style:Style)->bool{
        let Some(at)=self.sent.iter().position(|sent|sent.command.press==press) else{return false};
        match self.sent[at].resent{
            Resent::No=>self.again(at,style),
            Resent::Queued=>false,
            Resent::Yes=>{self.sent.remove(at);self.lost+=1;true}
        }
    }

    /// 🧯️ Forgets a press that could not be dispatched.
    pub(crate) fn forget(&mut self,press:&str){self.sent.retain(|sent|sent.command.press!=press);}

    /// 🧹️ Releases one edit per call; `false` once empty.
    pub(crate) fn pop(&mut self)->bool{self.queue.pop_back().is_some()||self.sent.pop_back().is_some()}
}
