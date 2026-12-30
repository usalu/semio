#[derive(Clone,Debug)] struct Rect{width:f64,height:f64}
#[derive(Clone,Debug)] enum Nest2dStockOutline{Rectangle(Rect)}
#[derive(Clone,Debug)] struct Stock{id:String,outline:Nest2dStockOutline}
#[derive(Clone,Debug)] struct Nest2dSnapshot{stock:Vec<Stock>}
fn validate_stock(stock:&Stock)->Result<(),()>{let Nest2dStockOutline::Rectangle(r)=&stock.outline;if r.width>0.0&&r.height>0.0{Ok(())}else{Err(())}}
fn stock_resize(document: &Nest2dSnapshot, keys: &[String], base: &[String], from: [f64; 2], to: [f64; 2]) -> Option<Nest2dSnapshot> {
    let [key] = keys else { return None };
    let mut parts = key.strip_prefix("stock-resize:")?.splitn(2, ':');
    let axis = parts.next()?;
    let id = parts.next()?;
    let [width, height] = base else { return None };
    let (width, height): (f64, f64) = (width.parse().ok()?, height.parse().ok()?);
    let mut next = document.clone();
    let stock = next.stock.iter_mut().find(|stock| stock.id == id)?;
    let Nest2dStockOutline::Rectangle(size) = &mut stock.outline else { return None };
    if size.width != width || size.height != height { return None; }
    if axis.contains('x') { size.width += to[0] - from[0]; }
    if axis.contains('y') { size.height += to[1] - from[1]; }
    validate_stock(stock).ok()?;
    Some(next)
}
fn main(){let doc=Nest2dSnapshot{stock:vec![Stock{id:"sheet".into(),outline:Nest2dStockOutline::Rectangle(Rect{width:100.,height:50.})}]};let keys=vec!["stock-resize:xy:sheet".into()];let base=vec!["100".into(),"50".into()];let origin=[100.,50.];assert!(stock_resize(&doc,&keys,&base,origin,[120.,60.]).is_some());assert!(stock_resize(&doc,&keys,&base,origin,[-1.,60.]).is_none());assert!(stock_resize(&doc,&keys,&base,origin,[110.,55.]).is_some());let mut peer=doc.clone();let Nest2dStockOutline::Rectangle(ref mut size)=peer.stock[0].outline;size.width=101.;assert!(stock_resize(&peer,&keys,&base,origin,[120.,60.]).is_none());println!("stock resize: valid, invalid, recovery and peer conflict passed");}
