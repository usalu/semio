//! 📚️ Streams complete UTF-8 segments before publishing their selected values.
use std::{collections::HashSet,fs::{self,File},hash::Hash,io::{self,BufRead,BufReader,Read},path::Path};

pub(super) fn scan_segment<T:Eq+Hash>(reader:impl Read,select:impl Fn(&str)->Option<T>)->io::Result<HashSet<T>>{
 let mut reader=BufReader::new(reader);let mut line=String::new();let mut selected=HashSet::new();
 loop{line.clear();if reader.read_line(&mut line)?==0{break;}if let Some(value)=select(&line){selected.insert(value);}}
 Ok(selected)
}

pub(super) fn scan_store<T:Eq+Hash>(store:&Path,select:impl Fn(&str)->Option<T>)->HashSet<T>{
 let mut selected=HashSet::new();
 let Ok(origins)=fs::read_dir(store.join("v1").join("origins")) else{return selected};
 for origin in origins.flatten(){for segment in fs::read_dir(origin.path().join("segments")).into_iter().flatten().flatten(){
  if let Ok(file)=File::open(segment.path()){if let Ok(rows)=scan_segment(file,&select){selected.extend(rows);}}
 }}
 selected
}
