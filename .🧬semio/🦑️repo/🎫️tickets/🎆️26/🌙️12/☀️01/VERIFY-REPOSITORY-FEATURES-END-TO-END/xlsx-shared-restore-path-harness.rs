#![allow(dead_code)]
struct Address { node_path: Vec<usize> }
struct Remove { address: Address, keep_row: bool }
enum XlsxMutation { SetCell(()), RemoveCell(Remove), Other }
/* SOURCE */
#[cfg(test)] mod tests {
    use super::*;
    fn parse(value:&str)->Vec<usize> { if value=="-" {vec![]} else {value.split(',').map(|x|x.parse().unwrap()).collect()} }
    #[test] fn matches_independent_xml_paths() {
        for (line,record) in include_str!("shared-restore-paths.tsv").lines().enumerate() {
            let fields:Vec<_>=record.split('\t').collect(); let keep_row=fields[0]=="1";
            let inverse=XlsxMutation::RemoveCell(Remove { address:Address { node_path:parse(fields[1]) },keep_row });
            assert_eq!(follower_after_anchor(&parse(fields[2]),&inverse).unwrap(),parse(fields[3]),"record {}",line+1);
        }
    }
    #[test] fn keeps_set_cell_paths_and_rejects_bad_or_overflowing_inputs() {
        assert_eq!(follower_after_anchor(&[1,2],&XlsxMutation::SetCell(())).unwrap(),vec![1,2]);
        assert!(follower_after_anchor(&[0],&XlsxMutation::Other).is_err());
        for keep_row in [false,true] {let inverse=XlsxMutation::RemoveCell(Remove {address:Address {node_path:vec![]},keep_row});assert!(follower_after_anchor(&[0],&inverse).is_err());}
        let inverse=XlsxMutation::RemoveCell(Remove {address:Address {node_path:vec![0,0]},keep_row:true});
        assert!(follower_after_anchor(&[0,usize::MAX],&inverse).is_err());
        assert_eq!(follower_after_anchor(&[0],&inverse).unwrap(),vec![0]);
    }
}
