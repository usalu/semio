fn compare(width:usize,height:usize,contours:&[Contour]) {
    let picture=Picture{width,height,pixels:vec![]};
    for rule in [false,true] {
        let dense=picture.coverage(contours,rule).unwrap();
        let mut mask=PolygonRows::new(dense.left,dense.top,dense.width,dense.height,contours,rule).unwrap();
        let mut row=CoverageRow::default();
        for y in 0..dense.height {
            assert!(mask.next_row(&mut row).unwrap());
            for x in 0..dense.width { assert_eq!(row.at(x).to_bits(),dense.at_local(x,y).to_bits(),"sample {x},{y}, rule {rule}"); }
        }
        assert!(!mask.next_row(&mut row).unwrap());
    }
}
fn oversize() {
    let mut mask=PolygonRows::new(0,0,8000,5000,&[vec![(0.0,0.0),(8000.0,0.0),(0.0,5000.0)]],false).unwrap();
    let mut row=CoverageRow::default();
    for y in 0..5000 {
        assert!(mask.next_row(&mut row).unwrap());
        if y<4999 {assert_eq!(row.at(0),1.0);} else {assert!(row.at(0)>0.0 && row.at(0)<1.0);}
        assert!(mask.resident_bytes()+row.resident_bytes()<4096);
        if y>10 {assert_eq!(row.at(7999),0.0);}
    }
    assert!(!mask.next_row(&mut row).unwrap());
}
fn main(){
    CASES
    let mut triangle=PolygonRows::new(0,0,16,16,&[vec![(0.0,0.0),(16.0,0.0),(0.0,16.0)]],false).unwrap();
    let mut row=CoverageRow::default();
    for _ in 0..3{assert!(triangle.next_row(&mut row).unwrap());}
    assert_eq!(row.at(13),ORACLE);
    oversize();
}
