/// 🔤️ Retains one R2010 TU value across bounded input and UTF-16 conversion turns.
struct DwgTuRead {
    position: usize,
    bit: usize,
    length: usize,
    units: Vec<u16>,
    converted: usize,
    high: Option<u16>,
    text: String,
    complete: bool,
}

impl DwgTuRead {
    fn open(bytes: &[u8], bit: usize) -> Result<Self, String> {
        let mut reader = DwgBitReader::at_bit(bytes, bit)?;
        let length = reader.read_bs()? as usize;
        Ok(Self { position: bit, bit: reader.bit_position(), length, units: Vec::with_capacity(length), converted: 0, high: None, text: String::new(), complete: false })
    }

    fn step(&mut self, bytes: &[u8]) -> Result<std::task::Poll<(String, usize)>, String> {
        use std::task::Poll;
        const WINDOW: usize = 256;
        if self.complete { return Err("DWG UTF-16 string was already consumed".into()); }
        if self.units.len() < self.length {
            let mut reader = DwgBitReader::at_bit(bytes, self.bit)?;
            let end = (self.units.len() + WINDOW).min(self.length);
            while self.units.len() < end {
                self.units.push(reader.read_rs().map_err(|error| format!("{error} in TU at bit {}, length {}", self.position, self.length))?);
            }
            self.bit = reader.bit_position();
            return Ok(Poll::Pending);
        }
        let end = (self.converted + WINDOW).min(self.length);
        while self.converted < end {
            let unit = self.units[self.converted];
            self.converted += 1;
            if let Some(high) = self.high.take() {
                if !(0xdc00..=0xdfff).contains(&unit) { return Err(Self::invalid()); }
                let code = 0x10000 + ((u32::from(high) - 0xd800) << 10) + u32::from(unit) - 0xdc00;
                self.text.push(char::from_u32(code).ok_or_else(Self::invalid)?);
            } else if (0xd800..=0xdbff).contains(&unit) {
                self.high = Some(unit);
            } else if (0xdc00..=0xdfff).contains(&unit) {
                return Err(Self::invalid());
            } else {
                self.text.push(char::from_u32(u32::from(unit)).ok_or_else(Self::invalid)?);
            }
        }
        if self.converted < self.length { return Ok(Poll::Pending); }
        if self.high.is_some() { return Err(Self::invalid()); }
        self.complete = true;
        Ok(Poll::Ready((std::mem::take(&mut self.text), self.bit)))
    }

    fn invalid() -> String {
        let error = String::from_utf16(&[0xd800]).unwrap_err();
        format!("invalid DWG UTF-16 string: {error}")
    }
}
