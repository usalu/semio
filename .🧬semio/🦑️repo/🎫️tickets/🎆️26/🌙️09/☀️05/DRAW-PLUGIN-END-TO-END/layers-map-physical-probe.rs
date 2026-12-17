//! 📏️ Measures the actual retained fixed-list backing used by a UI text map.
use semio_ui_contract as ui;
fn text(value:&str)->ui::UiText{ui::UiText::try_from_str(value).unwrap()}
fn main(){
 let mut rows=ui::UiFixedList::<(ui::UiText,ui::UiText)>::default();
 println!("text={} pair={}",std::mem::size_of::<ui::UiText>(),std::mem::size_of::<(ui::UiText,ui::UiText)>());
 for count in 0..=32 {
  if count>0 {rows.try_push((text(&format!("key{count:02}")),text("value"))).unwrap();}
  if [0,1,32].contains(&count){let copy=rows.clone();println!("rows={count} capacity={} allocated={} clone_allocated={}",rows.capacity(),rows.allocated_bytes(),copy.allocated_bytes());assert!(rows.allocated_bytes()>=count*std::mem::size_of::<(ui::UiText,ui::UiText)>());assert!(copy.allocated_bytes()<=rows.allocated_bytes());}
 }
}
