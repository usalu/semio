//! 📌️ Which finished paint previews stay over a surface: one per press, dropped only when the surface shows an image that
//! contains it, or the guest says it never lands. The native twin of the React host's `📌️held-previews`, rule for rule.
//!
//! @see the stroke correlation contract of the raster guest's press ledger (`✏️editor/🧾️press-ledger`).
use super::PaintTarget;
use serde::Deserialize;
use std::collections::{BTreeMap,HashMap,HashSet,VecDeque};

#[path = "🩹️patch/🦀️.rs"]
pub(crate) mod patch;

/// 🧠️ The presses and picture names a ledger remembers to compare dispatch order and coverage.
pub(crate) const REMEMBERED_PRESSES:usize=2048;

/// 🧾️ What one publication's `presses` member says about the presses of one layer.
#[derive(Clone,Debug,Default,Deserialize)]
#[serde(default)]
pub(crate) struct PressLedger{pub(crate) applied:Vec<String>,pub(crate) refused:Vec<String>,pub(crate) withdrawn:Vec<String>,pub(crate) failed:Vec<String>,pub(crate) oldest:Option<String>}

pub(crate) type Presses=BTreeMap<String,PressLedger>;

/// 📨️ The `presses` member of a published document, `None` for a guest that publishes none.
pub(crate) fn published_presses(document:&str)->Option<Presses>{
    #[derive(Deserialize)]
    struct Published{presses:Option<Presses>}
    serde_json::from_str::<Published>(document).ok()?.presses
}

/// 🪪️ The `session` member of a published document: new on every guest start.
pub(crate) fn published_session(document:&str)->Option<String>{
    #[derive(Deserialize)]
    struct Published{session:Option<String>}
    serde_json::from_str::<Published>(document).ok()?.session
}

/// 🖼️ What one publication says about the picture of a layer or mask: the name of the pixels it names and the name of the
/// pixels the surface shows, `None` while the named ones are still coming.
pub(crate) struct LayerPicture{pub(crate) named:String,pub(crate) shown:Option<String>}

/// 📎️ One finished stroke the surface still previews.
pub(crate) struct Held<P>{pub(crate) press:String,pub(crate) layer_id:String,pub(crate) target:PaintTarget,pub(crate) order:u64,seen:Option<String>,contained:bool,dispatched:bool,frames:u32,pub(crate) preview:P}

/// 🗂️ The held previews of one surface in the order dispatched. Until a publication carries `presses`, a preview goes as
/// soon as its layer shows other pixels than at its press.
pub(crate) struct HeldPreviews<P>{list:Vec<Held<P>>,orders:HashMap<String,u64>,ordered:VecDeque<String>,covers:HashMap<String,HashSet<String>>,covered:VecDeque<String>,presses:Presses,order:u64,listed:bool}

impl<P> Default for HeldPreviews<P>{
    fn default()->Self{Self{list:Vec::new(),orders:HashMap::new(),ordered:VecDeque::new(),covers:HashMap::new(),covered:VecDeque::new(),presses:Presses::new(),order:0,listed:false}}
}

impl<P> HeldPreviews<P>{
    pub(crate) fn entries(&self)->&[Held<P>]{&self.list}
    pub(crate) fn entries_mut(&mut self)->&mut [Held<P>]{&mut self.list}

    /// 🧾️ Whether a guest ever published `presses`; from then on only its word and its images drop a preview.
    pub(crate) fn correlated(&self)->bool{self.listed}

    /// 🔢️ The place of `press` among the presses of this surface, given on first sight.
    fn place(&mut self,press:&str)->u64{
        if let Some(&order)=self.orders.get(press){return order;}
        self.order+=1;
        self.orders.insert(press.to_owned(),self.order);
        self.ordered.push_back(press.to_owned());
        if self.ordered.len()>REMEMBERED_PRESSES{if let Some(oldest)=self.ordered.pop_front(){self.orders.remove(&oldest);}}
        self.order
    }

    pub(crate) fn add(&mut self,press:&str,layer_id:&str,target:PaintTarget,seen:Option<String>,preview:P){
        let order=self.place(press);
        self.list.push(Held{press:press.to_owned(),layer_id:layer_id.to_owned(),target,order,seen,contained:false,dispatched:false,frames:0,preview});
    }

    /// 📤️ Notes that the edit of `press` left the host, whether it holds a preview or not.
    pub(crate) fn dispatched(&mut self,press:&str){
        self.place(press);
        for held in self.list.iter_mut().filter(|held|held.press==press){held.dispatched=true;}
    }

    fn take(&mut self,mut gone:impl FnMut(&mut Held<P>)->bool)->Vec<Held<P>>{
        let mut removed=Vec::new();
        let mut kept=Vec::with_capacity(self.list.len());
        for mut held in self.list.drain(..){if gone(&mut held){removed.push(held);}else{kept.push(held);}}
        self.list=kept;
        removed
    }

    /// 🧯️ Ends the preview of a press whose dispatch failed.
    pub(crate) fn remove(&mut self,press:&str)->Vec<Held<P>>{self.take(|held|held.press==press)}

    /// ⏳️ Counts one frame and ends the previews no publication can name after `limit` of them: every one before a guest
    /// published `presses`, afterwards only those whose edit never left the host.
    pub(crate) fn expire(&mut self,limit:u32)->Vec<Held<P>>{
        let listed=self.listed;
        self.take(|held|{held.frames=held.frames.saturating_add(1);(!listed||!held.dispatched)&&held.frames>limit})
    }

    /// 🔄️ Ends every preview because the guest lost its presses, and returns them with how many were not contained.
    pub(crate) fn restart(&mut self)->(Vec<Held<P>>,usize){
        let gone=std::mem::take(&mut self.list);
        let lost=gone.iter().filter(|held|!held.contained).count();
        self.presses.clear();
        (gone,lost)
    }

    /// 🧺️ Ends the oldest previews while there are more than `count` or they cost more than `budget`; the newest stays.
    pub(crate) fn evict(&mut self,budget:usize,count:usize,cost:impl Fn(&P)->usize)->Vec<Held<P>>{
        let mut total=self.list.iter().map(|held|cost(&held.preview)).sum::<usize>();
        let mut drop=0;
        while drop+1<self.list.len()&&(total>budget||self.list.len()-drop>count){total-=cost(&self.list[drop].preview);drop+=1;}
        self.list.drain(..drop).collect()
    }

    /// 📥️ Takes the `presses` member of a publication, `None` when it has none.
    pub(crate) fn publish(&mut self,presses:Option<Presses>){
        self.listed|=presses.is_some();
        self.presses=presses.unwrap_or_default();
    }

    /// 👁️ Compares every preview with the publication and the pictures shown now and returns the ones that end.
    pub(crate) fn observe(&mut self,picture:impl Fn(&str,PaintTarget)->Option<LayerPicture>)->Vec<Held<P>>{
        let Self{list,orders,covers,covered,presses,listed,..}=self;
        let listed=*listed;
        let mut removed=Vec::new();
        let mut kept=Vec::with_capacity(list.len());
        for mut held in list.drain(..){
            let shown=picture(&held.layer_id,held.target);
            let gone=if !listed{
                shown.and_then(|picture|picture.shown).is_some_and(|shown|held.seen.as_ref()!=Some(&shown))
            }else{
                let ledger=presses.get(&held.layer_id);
                let names=|list:&[String]|list.iter().any(|press|*press==held.press);
                if ledger.is_some_and(|ledger|names(&ledger.refused)||names(&ledger.withdrawn)){true}else{
                    let oldest=ledger.and_then(|ledger|ledger.oldest.as_ref()).and_then(|press|orders.get(press));
                    held.contained|=ledger.is_some_and(|ledger|names(&ledger.applied))||oldest.is_some_and(|&oldest|held.order<oldest);
                    match shown{
                        None=>held.contained,
                        Some(picture)=>{
                            if held.contained{
                                if !covers.contains_key(&picture.named){
                                    covered.push_back(picture.named.clone());
                                    if covered.len()>REMEMBERED_PRESSES{if let Some(oldest)=covered.pop_front(){covers.remove(&oldest);}}
                                }
                                covers.entry(picture.named.clone()).or_default().insert(held.press.clone());
                            }
                            picture.shown.is_some_and(|shown|held.contained&&shown==picture.named||covers.get(&shown).is_some_and(|presses|presses.contains(&held.press)))
                        }
                    }
                }
            };
            if gone{removed.push(held);}else{kept.push(held);}
        }
        *list=kept;
        removed
    }

    /// 🧹️ Releases one preview per call; `None` once empty.
    pub(crate) fn pop(&mut self)->Option<Held<P>>{
        let held=self.list.pop();
        if held.is_none(){self.orders.clear();self.ordered.clear();self.covers.clear();self.covered.clear();self.presses.clear();}
        held
    }
}
