//! 🧪️ Dropped samples stay within a quarter pixel of what is sent.
use super::*;

#[test]
fn a_simplified_path_stays_within_a_quarter_pixel_of_the_drawn_one(){
    let drawn:Vec<[f64;2]>=(0..6000).map(|step|{let along=f64::from(step)*0.7;[along,200.0+40.0*(along/90.0).sin()]}).collect();
    let sent=simplified(&drawn);
    assert!(sent.len()<drawn.len()/3,"{}",sent.len());
    assert_eq!((sent.first(),sent.last()),(drawn.first(),drawn.last()));
    for point in &drawn{
        let away=sent.windows(2).map(|pair|{
            let ([x,y],[ax,ay],[bx,by])=(*point,pair[0],pair[1]);
            let (dx,dy)=(bx-ax,by-ay);
            let along=(((x-ax)*dx+(y-ay)*dy)/(dx*dx+dy*dy)).clamp(0.0,1.0);
            (x-ax-along*dx).hypot(y-ay-along*dy)
        }).fold(f64::INFINITY,f64::min);
        assert!(away<=TOLERANCE+1e-9,"{away}");
    }
    assert!(fits(&sent,8.0,1.0)&&!fits(&vec![[0.0,0.0];MAXIMUM_STROKE_POINTS+1],8.0,1.0));
}
