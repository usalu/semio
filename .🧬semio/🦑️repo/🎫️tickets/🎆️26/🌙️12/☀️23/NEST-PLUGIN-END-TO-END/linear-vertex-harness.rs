#[derive(Clone,Debug,PartialEq)] struct Plan{curve:Vec<[f64;2]>} struct Rules{linear:Option<Plan>}
fn refusal(_: &str, message: impl Into<String>)->String{message.into()}
fn number<T:std::str::FromStr>(s:&str)->Result<T,String>{s.trim().parse().map_err(|_|"number".into())}
fn finite(s:&str)->Result<f64,String>{let x:f64=number(s)?;if x.is_finite(){Ok(x)}else{Err("finite".into())}}
fn apply(mut rules:Rules,value:&str)->Result<Rules,String>{
            let mut fields = value.split(',');
            let index: usize = number(fields.next().unwrap_or(""))?;
            let point = [finite(fields.next().unwrap_or(""))?, finite(fields.next().unwrap_or(""))?];
            if fields.next().is_some() { return Err(refusal("nest2d.value.invalid", "a vertex requires number,x,y")); }
            let plan = rules.linear.as_mut().ok_or_else(|| refusal("nest2d.value.invalid", "linear mode is disabled"))?;
            let vertex = index.checked_sub(1).and_then(|index| plan.curve.get_mut(index)).ok_or_else(|| refusal("nest2d.value.invalid", "unknown linear vertex"))?;
            *vertex = point;
        
 if rules.linear.as_ref().unwrap().curve.windows(2).any(|p|p[0]==p[1]){return Err("degenerate".into())}Ok(rules)}
fn main(){let rules=||Rules{linear:Some(Plan{curve:vec![[0.,0.],[20.,0.],[20.,20.]]})};let next=apply(rules(),"2,25,5").unwrap();assert_eq!(next.linear.unwrap().curve,vec![[0.,0.],[25.,5.],[20.,20.]]);for value in ["0,1,1","4,1,1","2,NaN,1","2,0,0","2,1"]{assert!(apply(rules(),value).is_err(),"{value}");}println!("vertex input: indexed update and invalid inputs passed");}
