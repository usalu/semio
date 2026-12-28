//! 🗜️ Decoder of `EXT_meshopt_compression`: the vertex (attribute) codec, the triangle codec, the index sequence codec
//! and the octahedral, quaternion and exponential filters. Every length is checked before memory is reserved.
//!
//! @see https://github.com/KhronosGroup/glTF/tree/main/extensions/2.0/Vendor/EXT_meshopt_compression

/// 🧱️ The largest decompressed bufferView this decoder reserves.
const MAX_DECODED_BYTES: usize = 1 << 30;

struct Stream<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> Stream<'a> {
    fn take(&mut self, count: usize) -> Result<&'a [u8], String> {
        let end = self.at.checked_add(count).filter(|end| *end <= self.bytes.len()).ok_or("meshopt: truncated stream")?;
        let slice = &self.bytes[self.at..end];
        self.at = end;
        Ok(slice)
    }

    fn byte(&mut self) -> Result<u8, String> {
        Ok(self.take(1)?[0])
    }

    fn varint(&mut self) -> Result<u32, String> {
        let lead = self.byte()?;
        if lead < 128 {
            return Ok(u32::from(lead));
        }
        let mut result = u32::from(lead & 127);
        let mut shift = 7;
        for _ in 0..4 {
            let group = self.byte()?;
            result |= u32::from(group & 127) << shift;
            shift += 7;
            if group < 128 {
                break;
            }
        }
        Ok(result)
    }

    fn index(&mut self, last: u32) -> Result<u32, String> {
        let value = self.varint()?;
        Ok(last.wrapping_add((value >> 1) ^ 0u32.wrapping_sub(value & 1)))
    }
}

/// 📦️ Decompresses `count` elements of `stride` bytes written in `mode` and applies `filter`.
pub fn decode(source: &[u8], count: usize, stride: usize, mode: &str, filter: &str) -> Result<Vec<u8>, String> {
    let length = count.checked_mul(stride).filter(|length| *length <= MAX_DECODED_BYTES).ok_or("meshopt: decompressed size is too large")?;
    let mut output = match mode {
        "ATTRIBUTES" => decode_attributes(source, count, stride, length)?,
        "TRIANGLES" => decode_triangles(source, count, stride)?,
        "INDICES" => decode_sequence(source, count, stride)?,
        _ => return Err(format!("meshopt: unknown mode {mode:?}")),
    };
    match filter {
        "NONE" => {}
        "OCTAHEDRAL" if stride == 4 || stride == 8 => filter_octahedral(&mut output, stride),
        "QUATERNION" if stride == 8 => filter_quaternion(&mut output),
        "EXPONENTIAL" if stride % 4 == 0 => filter_exponential(&mut output),
        _ => return Err(format!("meshopt: filter {filter:?} does not apply to stride {stride}")),
    }
    Ok(output)
}

fn decode_attributes(source: &[u8], count: usize, stride: usize, length: usize) -> Result<Vec<u8>, String> {
    if stride == 0 || stride > 256 || stride % 4 != 0 {
        return Err("meshopt: attribute stride must be a multiple of 4 up to 256".into());
    }
    if length / 64 > source.len() {
        return Err("meshopt: stream is too short for the element count".into());
    }
    let mut stream = Stream { bytes: source, at: 0 };
    if stream.byte()? != 0xa0 {
        return Err("meshopt: unsupported vertex codec header".into());
    }
    let tail = stride.max(32);
    if source.len() < 1 + tail {
        return Err("meshopt: truncated vertex stream".into());
    }
    let mut last = source[source.len() - stride..].to_vec();
    stream.bytes = &source[..source.len() - tail];
    let block_size = ((8192 / stride) & !15).min(256);
    let mut output = vec![0u8; length];
    let mut deltas = [0u8; 256];
    let mut start = 0;
    while start < count {
        let block = block_size.min(count - start);
        let groups = block.div_ceil(16);
        for channel in 0..stride {
            let header = stream.take(groups.div_ceil(4))?;
            for group in 0..groups {
                decode_group(&mut stream, (header[group / 4] >> ((group % 4) * 2)) & 3, &mut deltas[group * 16..group * 16 + 16])?;
            }
            let mut previous = last[channel];
            for (element, delta) in deltas[..block].iter().enumerate() {
                previous = previous.wrapping_add((delta >> 1) ^ 0u8.wrapping_sub(delta & 1));
                output[(start + element) * stride + channel] = previous;
            }
            last[channel] = previous;
        }
        start += block;
    }
    if stream.at != stream.bytes.len() {
        return Err("meshopt: vertex stream has trailing data".into());
    }
    Ok(output)
}

fn decode_group(stream: &mut Stream<'_>, mode: u8, out: &mut [u8]) -> Result<(), String> {
    match mode {
        0 => out.fill(0),
        3 => out.copy_from_slice(stream.take(16)?),
        _ => {
            let bits = if mode == 1 { 2 } else { 4 };
            let sentinel = (1u8 << bits) - 1;
            let packed = stream.take(2 * bits)?;
            for (slot, value) in out.iter_mut().enumerate() {
                let code = (packed[slot * bits / 8] >> (8 - bits - (slot * bits) % 8)) & sentinel;
                *value = if code == sentinel { stream.byte()? } else { code };
            }
        }
    }
    Ok(())
}

fn write_index(output: &mut Vec<u8>, stride: usize, index: u32) -> Result<(), String> {
    if stride == 2 {
        output.extend_from_slice(&u16::try_from(index).map_err(|_| format!("meshopt: index {index} does not fit 16 bits"))?.to_le_bytes());
    } else {
        output.extend_from_slice(&index.to_le_bytes());
    }
    Ok(())
}

struct Fifos {
    edges: [(u32, u32); 16],
    vertices: [u32; 16],
    edge: usize,
    vertex: usize,
}

impl Fifos {
    fn push_vertex(&mut self, value: u32, advance: bool) {
        self.vertices[self.vertex] = value;
        self.vertex = (self.vertex + usize::from(advance)) & 15;
    }

    fn push_edge(&mut self, a: u32, b: u32) {
        self.edges[self.edge] = (a, b);
        self.edge = (self.edge + 1) & 15;
    }

    fn vertex_back(&self, back: usize) -> u32 {
        self.vertices[self.vertex.wrapping_sub(back) & 15]
    }
}

fn decode_triangles(source: &[u8], count: usize, stride: usize) -> Result<Vec<u8>, String> {
    if count % 3 != 0 || !(stride == 2 || stride == 4) {
        return Err("meshopt: triangle data needs a multiple of 3 indices of 2 or 4 bytes".into());
    }
    let triangles = count / 3;
    if source.len() < 1 + triangles + 16 {
        return Err("meshopt: truncated triangle stream".into());
    }
    let header = source[0];
    if header & 0xf0 != 0xe0 || header & 0x0f > 1 {
        return Err("meshopt: unsupported triangle codec header".into());
    }
    let fec_max = if header & 0x0f >= 1 { 13 } else { 15 };
    let codes = &source[1..1 + triangles];
    let table = &source[source.len() - 16..];
    let mut data = Stream { bytes: &source[..source.len() - 16], at: 1 + triangles };
    let mut fifo = Fifos { edges: [(u32::MAX, u32::MAX); 16], vertices: [u32::MAX; 16], edge: 0, vertex: 0 };
    let (mut next, mut last) = (0u32, 0u32);
    let mut output = Vec::with_capacity(count * stride);
    for &code in codes {
        let (a, b, c);
        if code < 0xf0 {
            let (edge_a, edge_b) = fifo.edges[fifo.edge.wrapping_sub(1 + usize::from(code >> 4)) & 15];
            (a, b) = (edge_a, edge_b);
            let fec = code & 15;
            if fec < fec_max {
                c = if fec == 0 { next } else { fifo.vertex_back(1 + usize::from(fec)) };
                next = next.wrapping_add(u32::from(fec == 0));
                fifo.push_vertex(c, fec == 0);
            } else {
                c = if fec != 15 { last.wrapping_add(u32::from(fec).wrapping_sub(u32::from(fec ^ 3))) } else { data.index(last)? };
                last = c;
                fifo.push_vertex(c, true);
            }
            fifo.push_edge(c, b);
            fifo.push_edge(a, c);
        } else {
            let (feb_zero, fec_zero);
            if code < 0xfe {
                let aux = table[usize::from(code & 15)];
                let (feb, fec) = (aux >> 4, aux & 15);
                a = next;
                next = next.wrapping_add(1);
                b = if feb == 0 { next } else { fifo.vertex_back(usize::from(feb)) };
                next = next.wrapping_add(u32::from(feb == 0));
                c = if fec == 0 { next } else { fifo.vertex_back(usize::from(fec)) };
                next = next.wrapping_add(u32::from(fec == 0));
                (feb_zero, fec_zero) = (feb == 0, fec == 0);
            } else {
                let aux = data.byte()?;
                let fea = if code == 0xfe { 0 } else { 15 };
                let (feb, fec) = (aux >> 4, aux & 15);
                if aux == 0 {
                    next = 0;
                }
                let mut first = 0;
                if fea == 0 {
                    first = next;
                    next = next.wrapping_add(1);
                }
                let mut second = if feb == 0 {
                    next = next.wrapping_add(1);
                    next.wrapping_sub(1)
                } else {
                    fifo.vertex_back(usize::from(feb))
                };
                let mut third = if fec == 0 {
                    next = next.wrapping_add(1);
                    next.wrapping_sub(1)
                } else {
                    fifo.vertex_back(usize::from(fec))
                };
                if fea == 15 {
                    first = data.index(last)?;
                    last = first;
                }
                if feb == 15 {
                    second = data.index(last)?;
                    last = second;
                }
                if fec == 15 {
                    third = data.index(last)?;
                    last = third;
                }
                (a, b, c) = (first, second, third);
                (feb_zero, fec_zero) = (feb == 0 || feb == 15, fec == 0 || fec == 15);
            }
            fifo.push_vertex(a, true);
            fifo.push_vertex(b, feb_zero);
            fifo.push_vertex(c, fec_zero);
            fifo.push_edge(b, a);
            fifo.push_edge(c, b);
            fifo.push_edge(a, c);
        }
        for index in [a, b, c] {
            write_index(&mut output, stride, index)?;
        }
    }
    if data.at != data.bytes.len() {
        return Err("meshopt: triangle stream has trailing data".into());
    }
    Ok(output)
}

fn decode_sequence(source: &[u8], count: usize, stride: usize) -> Result<Vec<u8>, String> {
    if !(stride == 2 || stride == 4) {
        return Err("meshopt: index data needs 2 or 4 byte indices".into());
    }
    if source.len() < 1 + count + 4 {
        return Err("meshopt: truncated index stream".into());
    }
    if source[0] & 0xf0 != 0xd0 || source[0] & 0x0f > 1 {
        return Err("meshopt: unsupported index codec header".into());
    }
    let mut data = Stream { bytes: &source[..source.len() - 4], at: 1 };
    let mut last = [0u32; 2];
    let mut output = Vec::with_capacity(count * stride);
    for _ in 0..count {
        let value = data.varint()?;
        let current = (value & 1) as usize;
        let value = value >> 1;
        last[current] = last[current].wrapping_add((value >> 1) ^ 0u32.wrapping_sub(value & 1));
        write_index(&mut output, stride, last[current])?;
    }
    if data.at != data.bytes.len() {
        return Err("meshopt: index stream has trailing data".into());
    }
    Ok(output)
}

fn round(value: f32) -> i32 {
    (value + if value >= 0.0 { 0.5 } else { -0.5 }) as i32
}

fn filter_octahedral(data: &mut [u8], stride: usize) {
    let width = stride / 4;
    let maximum = if width == 1 { 127.0 } else { 32767.0 };
    for element in data.chunks_exact_mut(stride) {
        let read = |slot: usize| if width == 1 { f32::from(element[slot] as i8) } else { f32::from(i16::from_le_bytes([element[2 * slot], element[2 * slot + 1]])) };
        let (mut x, mut y) = (read(0), read(1));
        let z = read(2) - x.abs() - y.abs();
        let t = z.min(0.0);
        x += if x >= 0.0 { t } else { -t };
        y += if y >= 0.0 { t } else { -t };
        let length = (x * x + y * y + z * z).sqrt();
        let scale = if length == 0.0 { 0.0 } else { maximum / length };
        for (slot, value) in [x, y, z].into_iter().enumerate() {
            let value = round(value * scale);
            if width == 1 {
                element[slot] = value as i8 as u8;
            } else {
                element[2 * slot..2 * slot + 2].copy_from_slice(&(value as i16).to_le_bytes());
            }
        }
    }
}

fn filter_quaternion(data: &mut [u8]) {
    for element in data.chunks_exact_mut(8) {
        let read = |slot: usize| i16::from_le_bytes([element[2 * slot], element[2 * slot + 1]]);
        let code = read(3);
        let scale = std::f32::consts::FRAC_1_SQRT_2 / f32::from(code | 3);
        let (x, y, z) = (f32::from(read(0)) * scale, f32::from(read(1)) * scale, f32::from(read(2)) * scale);
        let w = (1.0 - x * x - y * y - z * z).max(0.0).sqrt();
        let largest = (code & 3) as usize;
        for (offset, value) in [(1, x), (2, y), (3, z), (0, w)] {
            let slot = (largest + offset) & 3;
            element[2 * slot..2 * slot + 2].copy_from_slice(&(round(value * 32767.0) as i16).to_le_bytes());
        }
    }
}

fn filter_exponential(data: &mut [u8]) {
    for word in data.chunks_exact_mut(4) {
        let value = i32::from_le_bytes([word[0], word[1], word[2], word[3]]);
        let exponent = value >> 24;
        let mantissa = (value << 8) >> 8;
        let power = f64::from_bits(((exponent + 1023) as u64) << 52);
        word.copy_from_slice(&((power * f64::from(mantissa)) as f32).to_le_bytes());
    }
}
