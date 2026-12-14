//! 🧪 Bounded range recognition and coordinate laws.
use super::range_expression::{RangeExpressionScanner,RangeExpressionStatus};

fn scan(input:&str)->RangeExpressionStatus {
    let mut scanner=RangeExpressionScanner::new();
    for _ in 0..4096 {
        let (_,status)=scanner.advance(input,1).unwrap();
        if !matches!(status,RangeExpressionStatus::Progress){return status;}
    }
    panic!("scanner exceeded bound")
}

#[test]
fn rectangles_match_neutral_coordinates(){
    for line in include_str!("cases.tsv").lines(){
        let fields:Vec<_>=line.split('\t').collect();
        let RangeExpressionStatus::Complete(value)=scan(fields[0]) else {panic!("{}",fields[0])};
        let a:u32=fields[1].parse().unwrap();let b:u32=fields[2].parse().unwrap();let c:u32=fields[3].parse().unwrap();let d:u32=fields[4].parse().unwrap();
        let mut index=0;
        for row in a..=c {for col in b..=d {assert_eq!(value.coordinate(index),Some((row,col)));index+=1;}}
        assert_eq!(value.coordinate(index),None);
        if fields[0].contains(':') && fields[0].ends_with("1048576") {assert!(value.operation().is_none());}else{assert_eq!(value.operation(),Some((fields[5].chars().next().unwrap(),fields[6].parse().unwrap())));}
    }
}

#[test]
fn unsupported_and_limits_defer_without_partial_result(){
    for input in ["TRANSPOSE(A2:A4)","A2:A4+B2:B4","A2:A4+SUM(A2:A4)","A1:A1025","XFE1:XFE2","A0:A1","A1:A2*3+1","A1:A2*"] {assert!(matches!(scan(input),RangeExpressionStatus::NeedGeneral),"{input}");}
    let mut scanner=RangeExpressionScanner::new();assert_eq!(scanner.advance("A1:A2*3",0).unwrap().0,0);
}
