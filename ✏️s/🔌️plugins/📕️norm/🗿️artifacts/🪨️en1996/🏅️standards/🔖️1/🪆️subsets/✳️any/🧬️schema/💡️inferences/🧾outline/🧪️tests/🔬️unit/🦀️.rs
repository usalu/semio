use crate::outline::*;

#[test]
fn outline_field_count_matches_section_outline_length() {
    let outline = En1996Outline::compute(&En1996Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De));
    assert_eq!(outline.field_count as usize, outline.section_outline.len());
}

#[test]
fn outline_counts_walls() {
    let doc = En1996Snapshot::compliant_clay_wall();
    let o = En1996Outline::compute(&doc);
    assert_eq!(o.entry_count, 1);
    assert!(o.section_outline.iter().any(|field| field == "reliabilityClass"));
}
