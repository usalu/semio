#[derive(Debug,PartialEq,Eq)]
enum HistoryError { Extent, Finished, Allocation }

struct HistoryCursor {
    history: Vec<u8>, total: usize, expected: usize,
    cur: u8, nbits: u8, a: u32, b: u32, started: bool, finished: bool,
}

impl HistoryCursor {
    fn new(expected: usize) -> Result<Self, HistoryError> {
        let mut history = Vec::new();
        history.try_reserve_exact(WINDOW - 1).map_err(|_| HistoryError::Allocation)?;
        Ok(Self { history, total: 0, expected, cur: 0, nbits: 0, a: 1, b: 0, started: false, finished: false })
    }

    fn push(&mut self, data: &[u8], final_block: bool, output: &mut Vec<u8>) -> Result<(), HistoryError> {
        if self.finished { return Err(HistoryError::Finished); }
        let total = self.total.checked_add(data.len()).ok_or(HistoryError::Extent)?;
        if data.len() > ZLIB_ENCODE_BLOCK || total > self.expected || (final_block && total != self.expected) { return Err(HistoryError::Extent); }
        let size = self.history.len().checked_add(data.len()).ok_or(HistoryError::Extent)?;
        let mut all = Vec::new();
        all.try_reserve_exact(size).map_err(|_| HistoryError::Allocation)?;
        all.extend_from_slice(&self.history);
        all.extend_from_slice(data);
        let mut head = Vec::new();
        head.try_reserve_exact(HASH_SIZE).map_err(|_| HistoryError::Allocation)?;
        head.resize(HASH_SIZE, -1i32);
        let mut previous = Vec::new();
        previous.try_reserve_exact(WINDOW).map_err(|_| HistoryError::Allocation)?;
        previous.resize(WINDOW, -1i32);
        let reserve = data.len().checked_mul(9).and_then(|n| n.checked_add(24)).map(|n| n / 8 + 6).ok_or(HistoryError::Extent)?;
        output.try_reserve(reserve).map_err(|_| HistoryError::Allocation)?;
        let initial = output.len();
        let mut a=self.a;let mut b=self.b;
        for &byte in data { a=(a+u32::from(byte))%65521; b=(b+a)%65521; }
        if !self.started { output.extend_from_slice(&[0x78,0x01]); }
        let mut writer=BitWriter{out:output,cur:self.cur,nbits:self.nbits};
        let encoded = (|| -> Result<(), TryReserveError> {
            writer.write_bits(if final_block {0b011} else {0b010},3)?;
            let insert=|position:usize,head:&mut [i32],previous:&mut [i32]|{
                if position+MIN_MATCH<=all.len(){let hash=hash3(&all,position);previous[position&(WINDOW-1)]=head[hash];head[hash]=position as i32;}
            };
            let start=self.history.len();
            for i in 0..start { insert(i,&mut head,&mut previous); }
            let mut position=start;
            while position<all.len() {
                let found=longest_match(&all,position,&head,&previous,MAX_CHAIN);
                let length=found.map_or(1,|item|item.0);
                if let Some((length,distance))=found {
                    let (symbol,extra,bits)=length_symbol(length);let(code,n)=LITERAL_CODES[symbol];writer.write_bits(code,n)?;writer.write_bits(extra,bits)?;
                    let (symbol,extra,bits)=distance_symbol(distance);writer.write_bits(reverse_bits(symbol as u32,5),5)?;writer.write_bits(extra,bits)?;
                } else {let(code,n)=LITERAL_CODES[all[position] as usize];writer.write_bits(code,n)?;}
                for i in position..position+length {insert(i,&mut head,&mut previous);}
                position+=length;
            }
            let(code,n)=LITERAL_CODES[256];writer.write_bits(code,n)?;
            if final_block {writer.align_byte()?;writer.out.extend_from_slice(&((b<<16)|a).to_be_bytes());}
            Ok(())
        })();
        if encoded.is_err() { writer.out.truncate(initial); return Err(HistoryError::Allocation); }
        self.cur=writer.cur;self.nbits=writer.nbits;self.a=a;self.b=b;self.total=total;self.started=true;self.finished=final_block;
        self.history.clear();self.history.extend_from_slice(&all[all.len().saturating_sub(WINDOW-1)..]);
        Ok(())
    }
}
