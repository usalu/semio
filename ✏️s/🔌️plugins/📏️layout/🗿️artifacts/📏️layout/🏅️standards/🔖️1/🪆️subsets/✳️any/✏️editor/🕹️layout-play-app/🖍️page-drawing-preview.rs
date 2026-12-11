//! 🖍️ Bounded Page Drawing shape chrome in the same page-space as the painted canvas.
use std::fmt::Write;
struct Buffer<'a> { bytes: &'a mut [u8], len: usize }
impl std::fmt::Write for Buffer<'_> {
 fn write_str(&mut self, value: &str) -> std::fmt::Result {
  let end = self.len.checked_add(value.len()).ok_or(std::fmt::Error)?;
  let target = self.bytes.get_mut(self.len..end).ok_or(std::fmt::Error)?;
  target.copy_from_slice(value.as_bytes()); self.len = end; Ok(())
 }
}
/// 🖼️ Projects a Drawing shape into its page placement without allocating.
pub(super) fn shape_overlay<'a>(utility: &str, start: [f64; 2], end: [f64; 2], canvas: [f64; 2], page: [f64; 2], storage: &'a mut [u8]) -> Option<&'a str> {
 if !start.into_iter().chain(end).chain(canvas).chain(page).all(f64::is_finite) || canvas[0] <= 0.0 || canvas[1] <= 0.0 || page[0] <= 0.0 || page[1] <= 0.0 { return None }
 let map = |p: [f64;2]| [p[0] * (page[0]/canvas[0]), p[1] * (page[1]/canvas[1])];
 let [x1,y1] = map(start); let [x2,y2] = map(end);
 if ![x1,y1,x2,y2].into_iter().all(|value|value.is_finite() && value.abs() <= f64::MAX / 4.0) { return None }
 let mut out = Buffer { bytes: storage, len: 0 };
 write!(&mut out, "{{\"id\":\"layout.page-drawing-preview\",\"segments\":[").ok()?;
 match utility {
  "shapeLine" => { write!(&mut out, "{{\"kind\":\"move\",\"to\":[{},{}]}},{{\"kind\":\"line\",\"to\":[{},{}]}}",x1,y1,x2,y2).ok()?; },
  "shapeRect" => { let (l,r,t,b)=(x1.min(x2),x1.max(x2),y1.min(y2),y1.max(y2)); write!(&mut out, "{{\"kind\":\"move\",\"to\":[{},{}]}},{{\"kind\":\"line\",\"to\":[{},{}]}},{{\"kind\":\"line\",\"to\":[{},{}]}},{{\"kind\":\"line\",\"to\":[{},{}]}},{{\"kind\":\"close\"}}",l,t,r,t,r,b,l,b).ok()?; },
  "shapeEllipse" => { let (cx,cy,rx,ry)=((x1+x2)*0.5,(y1+y2)*0.5,(x2-x1).abs()*0.5,(y2-y1).abs()*0.5); let k=0.552_284_749_8; if ![cx,cy,rx,ry].into_iter().all(f64::is_finite) { return None } write!(&mut out, "{{\"kind\":\"move\",\"to\":[{},{}]}},{{\"kind\":\"cubic\",\"ctrl1\":[{},{}],\"ctrl2\":[{},{}],\"to\":[{},{}]}},{{\"kind\":\"cubic\",\"ctrl1\":[{},{}],\"ctrl2\":[{},{}],\"to\":[{},{}]}},{{\"kind\":\"cubic\",\"ctrl1\":[{},{}],\"ctrl2\":[{},{}],\"to\":[{},{}]}},{{\"kind\":\"cubic\",\"ctrl1\":[{},{}],\"ctrl2\":[{},{}],\"to\":[{},{}]}},{{\"kind\":\"close\"}}",cx,cy-ry,cx+rx*k,cy-ry,cx+rx,cy-ry*k,cx+rx,cy,cx+rx,cy+ry*k,cx+rx*k,cy+ry,cx,cy+ry,cx-rx*k,cy+ry,cx-rx,cy+ry*k,cx-rx,cy,cx-rx,cy-ry*k,cx-rx*k,cy-ry,cx,cy-ry).ok()?; },
  _ => return None,
 }
 write!(&mut out, "],\"fill\":{{\"color\":[0.15,0.45,0.95,0.12]}},\"stroke\":{{\"color\":[0.15,0.45,0.95,0.9],\"width\":1.5,\"screenSpace\":true}}}}").ok()?;
 let len=out.len; std::str::from_utf8(&storage[..len]).ok()
}

#[cfg(test)]
#[test]
fn page_shape_overlay_uses_the_rendered_canvas_scale() {
 let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("page-drawing-preview.json")).unwrap();
 for row in rows {
  let utility=row["utility"].as_str().unwrap();
  let start: [f64;2]=serde_json::from_value(row["start"].clone()).unwrap();
  let end: [f64;2]=serde_json::from_value(row["end"].clone()).unwrap();
  let canvas: [f64;2]=serde_json::from_value(row["canvas"].clone()).unwrap();
  let page: [f64;2]=serde_json::from_value(row["page"].clone()).unwrap();
  let mut bytes=[0;4096];
  let output=shape_overlay(utility,start,end,canvas,page,&mut bytes);
  if row["first"].is_null() { assert!(output.is_none()); continue }
  let parsed: serde_json::Value=serde_json::from_str(output.unwrap()).unwrap();
  assert_eq!(parsed["segments"][0]["to"],row["first"]);
  assert_eq!(parsed["segments"].as_array().unwrap().len(),row["count"].as_u64().unwrap() as usize);
 }
 let mut bytes=[0;32];
 assert!(shape_overlay("shapeLine",[0.0,0.0],[1.0,1.0],[1.0,1.0],[1.0,1.0],&mut bytes).is_none());
}
