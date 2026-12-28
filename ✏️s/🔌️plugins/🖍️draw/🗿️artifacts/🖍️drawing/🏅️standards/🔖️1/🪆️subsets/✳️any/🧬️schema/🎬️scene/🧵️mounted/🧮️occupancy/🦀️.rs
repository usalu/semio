//! 🧮️ Which geometry shells hold a state, kept when a shell is filled or emptied, so a maintenance turn looks at those and no others.

/// 🧮️ One bit per shell slot.
#[derive(Clone,Copy,Default)]
pub(super) struct Occupancy([u64;4]);

impl Occupancy{
    pub(super) fn set(&mut self,slot:usize){self.0[slot/64]|=1<<(slot%64);}
    pub(super) fn clear(&mut self,slot:usize){self.0[slot/64]&=!(1<<(slot%64));}
    /// 🔁️ The occupied slots from `cursor` on, then those before it.
    pub(super) fn from(self,cursor:usize)->impl Iterator<Item=usize>{
        let from=move|low:usize,high:usize|(0..4).flat_map(move|word|{
            let mut bits=self.0[word];
            std::iter::from_fn(move||(bits!=0).then(||{let at=word*64+bits.trailing_zeros() as usize;bits&=bits-1;at})).filter(move|slot|(low..high).contains(slot))
        });
        from(cursor,256).chain(from(0,cursor))
    }
}

#[cfg(test)]
mod laws{
    use super::Occupancy;

    #[test]
    fn a_turn_looks_at_the_occupied_shells_only(){
        let fixture:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).expect("occupancy cases");
        for case in fixture["cases"].as_array().expect("cases"){
            let mut occupied=Occupancy::default();
            for op in case["ops"].as_array().expect("ops"){
                let slot=op[1].as_u64().expect("slot") as usize;
                if op[0]=="set"{occupied.set(slot)}else{occupied.clear(slot)}
            }
            let visited:Vec<u64>=occupied.from(case["cursor"].as_u64().expect("cursor") as usize).map(|slot|slot as u64).collect();
            assert_eq!(serde_json::json!(visited),case["visited"],"{}",case["name"]);
        }
    }
}
