/// 🏷️ Parses one R2010 class per retained decoder turn.
pub struct DwgR2010ClassesRead {
    bytes: Vec<u8>,
    data_bit: usize,
    strings_bit: usize,
    data_end_bit: usize,
    expected: usize,
    classes: Vec<semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::DwgClass>,
    complete: bool,
}

impl DwgR2010ClassesRead {
    pub fn open(bytes: Vec<u8>) -> Result<Self, String> {
        if bytes.len() < 24 || bytes[..16] != DWG_SENTINEL_CLASSES_BEGIN {
            return Err("R2010 classes section sentinel is missing".into());
        }
        let total_bits = u32::from_le_bytes(bytes[20..24].try_into().unwrap()) as usize;
        let end_bit = 20usize.checked_mul(8).and_then(|value| value.checked_add(total_bits)).ok_or("R2010 classes end overflow")?;
        let (strings, data_end_bit) = r2010_string_stream(&bytes, end_bit)?;
        let strings_bit = strings.bit_position();
        let mut data = DwgBitReader::at_bit(&bytes, 24 * 8)?;
        let maximum_class = data.read_bl()? as u16;
        if !data.read_b()? { return Err("R2010 classes section standard marker is unset".into()); }
        let expected = maximum_class.saturating_sub(499) as usize;
        let data_bit = data.bit_position();
        Ok(Self { bytes, data_bit, strings_bit, data_end_bit, expected, classes: Vec::with_capacity(expected.min(4096)), complete: false })
    }

    pub fn step(&mut self) -> Result<std::task::Poll<Vec<semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::DwgClass>>, String> {
        use std::task::Poll;
        if self.complete { return Err("R2010 classes were already consumed".into()); }
        if self.classes.len() >= self.expected || self.data_bit >= self.data_end_bit {
            self.complete = true;
            return Ok(Poll::Ready(std::mem::take(&mut self.classes)));
        }
        let mut data = DwgBitReader::at_bit(&self.bytes, self.data_bit)?;
        let mut strings = DwgBitReader::at_bit(&self.bytes, self.strings_bit)?;
        let number = data.read_bs()?;
        let proxy_flags = u32::from(data.read_bs()?);
        let application_name = strings.read_tu()?;
        let cpp_class_name = strings.read_tu()?;
        let dxf_name = strings.read_tu()?;
        let was_zombie = data.read_b()?;
        let item_class_id = data.read_bs()?;
        let object_count = data.read_bl()?;
        let dwg_version = data.read_bl()?;
        let maintenance_version = data.read_bl()?;
        let reserved_values = vec![data.read_bl()?, data.read_bl()?];
        self.data_bit = data.bit_position();
        self.strings_bit = strings.bit_position();
        self.classes.push(semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::DwgClass { number, proxy_flags, application_name, cpp_class_name, dxf_name, was_zombie, item_class_id, object_count, dwg_version, maintenance_version, reserved_values });
        Ok(Poll::Pending)
    }
}
