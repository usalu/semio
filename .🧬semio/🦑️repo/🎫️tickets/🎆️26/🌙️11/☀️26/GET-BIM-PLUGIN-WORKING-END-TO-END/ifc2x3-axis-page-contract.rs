#[derive(Clone,Copy,Debug,Eq,PartialEq)]
enum State { Absent, Empty, Donor, Issued, Closing, Retiring, Closed }
fn step(s: State, op: &str, funded: bool) -> State {
 if !funded {return s}
 match (s,op) {
  (State::Absent,"admit")=>State::Empty,
  (State::Empty,"donor")=>State::Donor,
  (State::Donor,"issue")=>State::Issued,
  (State::Issued,"issue")=>State::Issued,
  (State::Donor | State::Issued | State::Empty,"close")=>State::Closing,
  (State::Closing,"retire")=>State::Retiring,
  (State::Retiring,"finish")=>State::Closed,
  _=>panic!("invalid transition")
 }
}
fn main(){
 let mut s=State::Absent;
 for (op,funded,expected) in [("admit",false,State::Absent),("admit",true,State::Empty),("donor",false,State::Empty),("donor",true,State::Donor),("issue",false,State::Donor),("close",false,State::Donor),("close",true,State::Closing),("retire",false,State::Closing),("retire",true,State::Retiring),("finish",true,State::Closed)] { s=step(s,op,funded); assert_eq!(s,expected); }
 let mut x=State::Absent;for op in ["admit","donor","issue","issue"]{x=step(x,op,true)}assert_eq!(x,State::Issued); println!("axis page denial/replay and cancel contract passed");
}
