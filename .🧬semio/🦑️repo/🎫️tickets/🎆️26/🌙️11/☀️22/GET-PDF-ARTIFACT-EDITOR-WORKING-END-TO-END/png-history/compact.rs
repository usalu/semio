#[derive(Clone,Copy)]
struct CompactUndo { hash:u32, old_head:u32, slot:u32, old_prev:u32, old_tag:u32 }
struct CompactCursor {
    bytes:Vec<u8>, head:Vec<u32>, prev:Vec<u32>, tag:Vec<u32>,
    total:usize, next_insert:usize, expected:usize, cur:u8, nbits:u8, a:u32, b:u32,
    started:bool, finished:bool, insertions:usize,
}
impl CompactCursor {
    fn new(expected:usize)->Result<Self,HistoryError>{
        if expected as u128 > u128::from(u32::MAX) { return Err(HistoryError::Extent); }
        fn table<T:Clone>(n:usize,value:T)->Result<Vec<T>,HistoryError>{let mut v=Vec::new();v.try_reserve_exact(n).map_err(|_|HistoryError::Allocation)?;v.resize(n,value);Ok(v)}
        Ok(Self{bytes:table(WINDOW,0)?,head:table(HASH_SIZE,u32::MAX)?,prev:table(WINDOW,u32::MAX)?,tag:table(WINDOW,u32::MAX)?,total:0,next_insert:0,expected,cur:0,nbits:0,a:1,b:0,started:false,finished:false,insertions:0})
    }
    fn push(&mut self,data:&[u8],final_block:bool,output:&mut Vec<u8>)->Result<(),HistoryError>{
        if self.finished{return Err(HistoryError::Finished)}
        let end=self.total.checked_add(data.len()).ok_or(HistoryError::Extent)?;
        if data.len()>ZLIB_ENCODE_BLOCK||end>self.expected||(final_block&&end!=self.expected){return Err(HistoryError::Extent)}
        let max_logs=data.len().checked_add(2).ok_or(HistoryError::Extent)?;
        let mut undo=Vec::<CompactUndo>::new();undo.try_reserve_exact(max_logs).map_err(|_|HistoryError::Allocation)?;
        let reserve=data.len().checked_mul(9).and_then(|n|n.checked_add(24)).map(|n|n/8+6).ok_or(HistoryError::Extent)?;
        output.try_reserve(reserve).map_err(|_|HistoryError::Allocation)?;
        let original=output.len();let base=self.total;let mut next=self.next_insert;let mut count=0;
        let mut a=self.a;let mut b=self.b;for &byte in data{a=(a+u32::from(byte))%65521;b=(b+a)%65521;}
        if !self.started{output.extend_from_slice(&[0x78,0x01]);}
        let mut writer=BitWriter{out:output,cur:self.cur,nbits:self.nbits};
        let encoded=(||->Result<(),TryReserveError>{
            writer.write_bits(if final_block{0b011}else{0b010},3)?;
            let get=|position:usize|->u8{if position>=base{data[position-base]}else{self.bytes[position&(WINDOW-1)]}};
            let hash=|position:usize|->usize{let v=u32::from(get(position))|(u32::from(get(position+1))<<8)|(u32::from(get(position+2))<<16);((v.wrapping_mul(0x9E3779B1))>>(32-HASH_BITS)) as usize};
            let insert=|position:usize,head:&mut [u32],prev:&mut [u32],tag:&mut [u32],undo:&mut Vec<CompactUndo>|{
                let hash=hash(position);let slot=position&(WINDOW-1);
                let stored=u32::try_from(position).expect("position bounded by admitted extent");
                undo.push(CompactUndo{hash:u32::try_from(hash).expect("hash bound"),old_head:head[hash],slot:u32::try_from(slot).expect("slot bound"),old_prev:prev[slot],old_tag:tag[slot]});
                prev[slot]=head[hash];tag[slot]=stored;head[hash]=stored;
            };
            while next<base && next.checked_add(MIN_MATCH).is_some_and(|x|x<=end){insert(next,&mut self.head,&mut self.prev,&mut self.tag,&mut undo);next+=1;count+=1;}
            let mut position=base;
            while position<end{
                let mut best_len=0usize;let mut best_dist=0usize;
                if position.checked_add(MIN_MATCH).is_some_and(|x|x<=end){
                    let mut candidate=self.head[hash(position)];let min=position.saturating_sub(WINDOW-1);let mut chain=0;
                    while candidate!=u32::MAX&&(candidate as usize)>=min&&(candidate as usize)<position&&chain<MAX_CHAIN{
                        let slot=(candidate as usize)&(WINDOW-1);if self.tag[slot]!=candidate{break}
                        let absolute=candidate as usize;
                        let limit=(end-position).min(MAX_MATCH);let mut length=0;
                        while length<limit&&get(absolute+length)==get(position+length){length+=1;}
                        if length>best_len{best_len=length;best_dist=position-absolute;if length==limit{break}}
                        candidate=self.prev[slot];chain+=1;
                    }
                }
                let length=if best_len>=MIN_MATCH{best_len}else{1};
                if best_len>=MIN_MATCH{
                    let(symbol,extra,bits)=length_symbol(best_len);let(code,n)=LITERAL_CODES[symbol];writer.write_bits(code,n)?;writer.write_bits(extra,bits)?;
                    let(symbol,extra,bits)=distance_symbol(best_dist);writer.write_bits(reverse_bits(symbol as u32,5),5)?;writer.write_bits(extra,bits)?;
                }else{let(code,n)=LITERAL_CODES[usize::from(get(position))];writer.write_bits(code,n)?;}
                let until=position+length;
                while next<until&&next.checked_add(MIN_MATCH).is_some_and(|x|x<=end){insert(next,&mut self.head,&mut self.prev,&mut self.tag,&mut undo);next+=1;count+=1;}
                position=until;
            }
            let(code,n)=LITERAL_CODES[256];writer.write_bits(code,n)?;
            if final_block{writer.align_byte()?;writer.out.extend_from_slice(&((b<<16)|a).to_be_bytes());}
            Ok(())
        })();
        if encoded.is_err(){for undo in undo.into_iter().rev(){self.head[undo.hash as usize]=undo.old_head;self.prev[undo.slot as usize]=undo.old_prev;self.tag[undo.slot as usize]=undo.old_tag;}writer.out.truncate(original);return Err(HistoryError::Allocation)}
        for (i,&byte) in data.iter().enumerate(){self.bytes[(base+i)&(WINDOW-1)]=byte;}
        self.total=end;self.next_insert=next;self.cur=writer.cur;self.nbits=writer.nbits;self.a=a;self.b=b;self.started=true;self.finished=final_block;self.insertions+=count;
        Ok(())
    }
}
