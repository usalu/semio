//! 🧪️ Schema-vector tests of the selected WAL tail payload budget.
#[path = "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗿️artifact/⚙️engine/📈️ledger-tail/⚖️payload-budget/🦀️.rs"] mod budget;
#[test] fn vector_0(){let b=budget::TailPayloadBudget::new(Some(8));assert_eq!(b.used(),0);}
#[test] fn vector_1(){let mut b=budget::TailPayloadBudget::new(Some(8));let mut accepted=true;if accepted { accepted = b.charge(true,2,3).is_ok(); }assert_eq!(accepted,true);assert_eq!(b.used(),5);}
#[test] fn vector_2(){let mut b=budget::TailPayloadBudget::new(Some(8));let mut accepted=true;if accepted { accepted = b.charge(true,3,2).is_ok(); }if accepted { accepted = b.charge(true,1,2).is_ok(); }assert_eq!(accepted,true);assert_eq!(b.used(),8);}
#[test] fn vector_3(){let mut b=budget::TailPayloadBudget::new(Some(8));let mut accepted=true;if accepted { accepted = b.charge(true,3,2).is_ok(); }if accepted { accepted = b.charge(true,2,2).is_ok(); }assert_eq!(accepted,false);assert_eq!(b.used(),5);}
#[test] fn vector_4(){let mut b=budget::TailPayloadBudget::new(Some(8));let mut accepted=true;if accepted { accepted = b.charge(false,100,100).is_ok(); }if accepted { accepted = b.charge(true,1,1).is_ok(); }assert_eq!(accepted,true);assert_eq!(b.used(),2);}
#[test] fn vector_5(){let mut b=budget::TailPayloadBudget::new(Some(8));let mut accepted=true;if accepted { accepted = b.charge(true,0,0).is_ok(); }assert_eq!(accepted,true);assert_eq!(b.used(),0);}
#[test] fn overflow_refused(){let mut b=budget::TailPayloadBudget::new(Some(usize::MAX));assert!(b.charge(true,usize::MAX,1).is_err());assert_eq!(b.used(),0);}
#[test] fn absent_limit_preserves_reader(){let mut b=budget::TailPayloadBudget::new(None);assert!(b.charge(true,usize::MAX,usize::MAX).is_ok());assert_eq!(b.used(),0);}
