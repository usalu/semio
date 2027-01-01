//! 🧪️ Exact integer comparison law witnesses.
use super::{compare_integer_float,compare_integer_lexemes};
use std::cmp::Ordering::{Equal,Greater,Less};

#[test]
fn exact_arbitrary_decimal_and_float_order(){
 for (left,right,expected) in [("9007199254740992","9007199254740993",Less),("-9007199254740993","-9007199254740992",Less),("18446744073709551616000000000000000000000001","18446744073709551616000000000000000000000000",Greater),("-0000","0",Equal),("+0002","2",Equal)] {assert_eq!(compare_integer_lexemes(left,right),Some(expected));}
 for (integer,float,expected) in [("2",2.0,Equal),("9007199254740993",9007199254740992.0,Greater),("-2",-2.5,Greater),("2",2.5,Less),("0",-0.0,Equal)] {assert_eq!(compare_integer_float(integer,float),Some(expected));}
 for invalid in ["","+","-","2.0"," 2","−2"] {assert_eq!(compare_integer_lexemes(invalid,"0"),None);}
 assert_eq!(compare_integer_float("1",f64::INFINITY),None);
}

#[test]
fn equal_numeric_values_hash_alike(){
 use super::{hash_finite_number,hash_integer_lexeme};use std::hash::{DefaultHasher,Hasher};
 for(integer,float)in [("2",2.0),("-0000",-0.0),("9007199254740992",9007199254740992.0)]{let(mut left,mut right)=(DefaultHasher::new(),DefaultHasher::new());assert!(hash_integer_lexeme(integer,&mut left));assert!(hash_finite_number(float,&mut right));assert_eq!(left.finish(),right.finish());}
}
