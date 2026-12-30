use super::{member, short, stud};

#[test]
fn a_reader_sees_the_part_of_the_id_that_tells_the_rows_apart() {
    for (id, shown) in [("beam-B1", "B1"), ("girder-G1", "G1"), ("col-C1", "C1"), ("slab-S3-point-load", "S3-point-load"), ("case-frequency", "frequency"), ("Main girder", "Main girder"), ("beam-", "beam-"), ("", "")] {
        assert_eq!(short(id), shown);
    }
    for (id, shown) in [("beam-B1-stud-3", "3"), ("edge stud", "edge stud"), ("beam-B1-stud-", "beam-B1-stud-")] {
        assert_eq!(stud(id), shown);
    }
    for (collection, id, en, de) in [("beams", "beam-B1", "beam B1", "Träger B1"), ("columns", "col-C1", "column C1", "Stütze C1"), ("slabs", "slab-S1", "slab S1", "Decke S1"), ("cases", "case-frequency", "frequency", "frequency")] {
        assert_eq!(member(collection, id), (en.to_owned(), de.to_owned()));
    }
}
