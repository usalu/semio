//! 📊️ Fixed-size native record and table rows for a completed specular run.

use semio_acoustic_simulation::{OCTAVE_BANDS, specular::{SpecularAnalysis, SpecularBand, SpecularMetrics, SpecularResultRef}};

const MAGIC: &[u8;8] = b"ACSPEC01";
const ID_BYTES: usize = 512;
const RECORD_SIZE: usize = 41;
const RECORDS_OFFSET: usize = 20+2*ID_BYTES;
pub(super) const RESULT_BYTES: usize = RECORDS_OFFSET+7*RECORD_SIZE;

fn values(metrics:&SpecularMetrics) -> [Option<f64>;5] {
    [metrics.clarity50,metrics.clarity80,metrics.definition50,metrics.direct_to_reverberant,metrics.centre_time]
}
fn valid_metrics(metrics:&SpecularMetrics) -> bool {
    values(metrics).into_iter().flatten().all(f64::is_finite)
        && metrics.definition50.is_none_or(|value| (0.0..=1.0).contains(&value))
        && metrics.centre_time.is_none_or(|value| value>=0.0)
}
fn expected_paths(order:u32) -> usize { let n=order as usize; 1+2*n*(n+1)*(2*n+1)/3+2*n }
fn valid_id(id:&str) -> bool { !id.is_empty() && id.chars().count()<=128 && id.len()<=ID_BYTES }

/// 📦️ Encodes the schema-aligned owned result into a fixed private payload.
pub(super) fn encode(result:&SpecularAnalysis) -> Result<[u8;RESULT_BYTES], &'static str> {
    encode_parts(result.model,&result.source_id,&result.receiver_id,result.max_order,result.path_count,&result.broadband,&result.bands)
}

/// 🧮️ Encodes borrowed IDs and inline metrics without allocating.
pub(super) fn encode_ref(result:&SpecularResultRef<'_>) -> Result<[u8;RESULT_BYTES], &'static str> {
    encode_parts(result.model,result.source_id,result.receiver_id,result.max_order,result.path_count,&result.broadband,&result.bands)
}

/// 📦️ Encodes the schema-aligned result into a fixed, versioned private payload.
fn encode_parts(model:&str,source_id:&str,receiver_id:&str,max_order:u32,path_count:usize,broadband:&SpecularMetrics,bands:&[SpecularBand;6]) -> Result<[u8;RESULT_BYTES], &'static str> {
    if model!="specular" || !(2..=40).contains(&max_order) || path_count!=expected_paths(max_order) || !valid_id(source_id) || !valid_id(receiver_id) || !valid_metrics(broadband) { return Err("invalid specular result"); }
    if bands.iter().enumerate().any(|(i,band)| band.frequency!=OCTAVE_BANDS[i] || !valid_metrics(&band.metrics)) { return Err("invalid specular bands"); }
    let mut output=[0;RESULT_BYTES];
    output[..8].copy_from_slice(MAGIC); output[8..12].copy_from_slice(&max_order.to_le_bytes());
    output[12..16].copy_from_slice(&(path_count as u32).to_le_bytes());
    output[16..18].copy_from_slice(&(source_id.len() as u16).to_le_bytes());
    output[18..20].copy_from_slice(&(receiver_id.len() as u16).to_le_bytes());
    output[20..20+source_id.len()].copy_from_slice(source_id.as_bytes());
    output[20+ID_BYTES..20+ID_BYTES+receiver_id.len()].copy_from_slice(receiver_id.as_bytes());
    for (index,metrics) in std::iter::once(broadband).chain(bands.iter().map(|band| &band.metrics)).enumerate() {
        let offset=RECORDS_OFFSET+index*RECORD_SIZE;
        for (field,value) in values(metrics).into_iter().enumerate() {
            if let Some(value)=value { output[offset] |= 1<<field; output[offset+1+field*8..offset+9+field*8].copy_from_slice(&value.to_le_bytes()); }
        }
    }
    Ok(output)
}

/// 📖️ Decodes a complete payload and rejects malformed or noncanonical records.
pub(super) fn decode(input:&[u8]) -> Result<SpecularAnalysis, &'static str> {
    if input.len()!=RESULT_BYTES || &input[..8]!=MAGIC { return Err("invalid specular payload"); }
    let order=u32::from_le_bytes(input[8..12].try_into().unwrap());
    let count=u32::from_le_bytes(input[12..16].try_into().unwrap()) as usize;
    let source_len=u16::from_le_bytes(input[16..18].try_into().unwrap()) as usize;
    let receiver_len=u16::from_le_bytes(input[18..20].try_into().unwrap()) as usize;
    if source_len>ID_BYTES || receiver_len>ID_BYTES { return Err("invalid specular identifiers"); }
    let source_id=std::str::from_utf8(&input[20..20+source_len]).map_err(|_| "invalid source identifier")?.to_owned();
    let receiver_id=std::str::from_utf8(&input[20+ID_BYTES..20+ID_BYTES+receiver_len]).map_err(|_| "invalid receiver identifier")?.to_owned();
    let mut records=std::array::from_fn::<_,7,_>(|_| SpecularMetrics::default());
    for (index,metrics) in records.iter_mut().enumerate() {
        let offset=RECORDS_OFFSET+index*RECORD_SIZE; let flags=input[offset];
        if flags & !0x1f != 0 { return Err("invalid metric mask"); }
        let fields=std::array::from_fn::<_,5,_>(|field| {
            (flags & (1<<field) != 0).then(|| f64::from_le_bytes(input[offset+1+field*8..offset+9+field*8].try_into().unwrap()))
        });
        *metrics=SpecularMetrics { clarity50:fields[0], clarity80:fields[1], definition50:fields[2], direct_to_reverberant:fields[3], centre_time:fields[4] };
    }
    let result=SpecularAnalysis { model:"specular", source_id, receiver_id, max_order:order, path_count:count,
        broadband:records[0].clone(), bands:std::array::from_fn(|i| SpecularBand { frequency:OCTAVE_BANDS[i], metrics:records[i+1].clone() }) };
    if encode(&result)?.as_slice()!=input { return Err("noncanonical specular payload"); }
    Ok(result)
}

/// 🧮️ Formats exactly one broadband and six octave rows for the native table.
pub(super) fn table_rows(result:&SpecularAnalysis, broadband_label:&str, decimal_comma:bool) -> Vec<Vec<String>> {
    let display = |value:Option<f64>, factor:f64| value.map_or_else(|| "—".into(), |value| {
        let text=format!("{:.3}",value*factor); if decimal_comma { text.replace('.',",") } else { text }
    });
    std::iter::once((broadband_label.to_owned(),&result.broadband))
        .chain(result.bands.iter().map(|band| (band.frequency.to_string(),&band.metrics)))
        .map(|(label,m)| vec![label,display(m.clarity50,1.0),display(m.clarity80,1.0),display(m.definition50,100.0),display(m.direct_to_reverberant,1.0),display(m.centre_time,1000.0)])
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_acoustic_simulation::{default_scene, specular::analyze};

    #[test]
    fn result_record_round_trips_and_rejects_bad_values() {
        let scene=default_scene();
        let expected=analyze(&scene,"source-1","receiver-1",2).unwrap();
        let bytes=encode(&expected).unwrap();
        let mut cursor=semio_acoustic_simulation::specular::SpecularCursor::new(&scene,"source-1","receiver-1",2).unwrap();
        while !cursor.advance(7).unwrap().finished {}
        assert_eq!(encode_ref(&cursor.result_ref().unwrap()).unwrap(),bytes);
        assert_eq!(decode(&bytes).unwrap(),expected);
        let mut bad=bytes; bad[0]=0; assert!(decode(&bad).is_err());
        let mut bad=bytes; bad[RECORDS_OFFSET] |= 0x80; assert!(decode(&bad).is_err());
        let mut bad=expected.clone(); bad.broadband.centre_time=Some(f64::NAN); assert!(encode(&bad).is_err());
        let mut bad=expected.clone(); bad.path_count+=1; assert!(encode(&bad).is_err());
        let mut long=expected; long.source_id="😀".repeat(128);
        assert_eq!(decode(&encode(&long).unwrap()).unwrap(),long);
    }

    #[test]
    fn fixed_table_rows_include_broadband_and_six_octaves() {
        let scene=default_scene(); let result=analyze(&scene,"source-1","receiver-1",2).unwrap();
        let english=table_rows(&result,"Broadband",false);
        let german=table_rows(&result,"Breitband",true);
        assert_eq!(english.len(),7); assert!(english.iter().all(|row| row.len()==6));
        assert_eq!(english[0][0],"Broadband"); assert_eq!(german[0][0],"Breitband");
        assert_eq!(english[1][0],"125"); assert_eq!(english[6][0],"4000");
        assert!(english[0][3].contains('.')); assert!(german[0][3].contains(','));
        let mut scene=scene; scene.room.boundaries=[[1.0;6];6];
        let result=analyze(&scene,"source-1","receiver-1",2).unwrap();
        let rows=table_rows(&result,"Broadband",false);
        assert_eq!(rows[0][1],"—"); assert_eq!(rows[0][3],"100.000");
    }
}
