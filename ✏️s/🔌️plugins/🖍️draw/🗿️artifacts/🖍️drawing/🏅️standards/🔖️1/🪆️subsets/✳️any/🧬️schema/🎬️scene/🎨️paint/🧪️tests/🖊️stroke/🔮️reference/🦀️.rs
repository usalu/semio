//! 🔮️ Third-party polygon boolean reference confined to tests behind a first-party region interface.
use i_overlay::core::fill_rule::FillRule;
use i_overlay::core::overlay_rule::OverlayRule;
use i_overlay::float::single::SingleFloatOverlay;
pub type Contours=Vec<Vec<[f64;2]>>;
/// 📐️ Reference regions expose only exact areas of Nonzero contour sets and their symmetric difference.
pub trait ReferenceRegion{
 fn union_area(&self,contours:&Contours)->f64;
 fn symmetric_difference_area(&self,left:&Contours,right:&Contours)->f64;
}
pub struct IOverlay;
fn shape_area(shapes:&[Vec<Vec<[f64;2]>>])->f64{shapes.iter().map(|shape|shape.iter().enumerate().map(|(at,contour)|{let area=contour_area(contour).abs();if at==0{area}else{-area}}).sum::<f64>()).sum()}
/// 📏️ Shoelace area with the signed orientation of the contour.
pub fn contour_area(contour:&[[f64;2]])->f64{(0..contour.len()).map(|at|{let a=contour[at];let b=contour[(at+1)%contour.len()];a[0]*b[1]-a[1]*b[0]}).sum::<f64>()/2.0}
impl ReferenceRegion for IOverlay{
 fn union_area(&self,contours:&Contours)->f64{shape_area(&contours.overlay(&Contours::new(),OverlayRule::Subject,FillRule::NonZero))}
 fn symmetric_difference_area(&self,left:&Contours,right:&Contours)->f64{shape_area(&left.overlay(right,OverlayRule::Xor,FillRule::NonZero))}
}
