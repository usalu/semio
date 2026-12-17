
    fn measure_text_turn(&mut self, text: &impl Utf8Text) -> bool {
        let chunks = text.text_chunk_count();
        let mut budget = 64;
        while budget > 0 && self.chunk < chunks {
            let bytes = text.text_chunk(self.chunk).unwrap_or("").as_bytes();
            let remaining = bytes.get(self.offset..).unwrap_or_default();
            let count = budget.min(remaining.len());
            for &byte in &remaining[..count] {
                match byte {
                    b'\n' if self.carriage => {}
                    b'\n' | b'\r' => {
                        self.columns = self.columns.max(self.current);
                        self.current = 0;
                        self.lines += 1;
                    }
                    byte if byte & 0xC0 != 0x80 => self.current += 1,
                    _ => {}
                }
                self.carriage = byte == b'\r';
            }
            self.offset += count;
            budget -= count;
            if budget > 0 {
                self.chunk += 1;
                self.offset = 0;
                budget -= 1;
            }
        }
        self.chunk == chunks
    }
