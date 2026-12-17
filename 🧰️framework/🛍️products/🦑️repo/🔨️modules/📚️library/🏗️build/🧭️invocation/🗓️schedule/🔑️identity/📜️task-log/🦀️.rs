//! 📜 The durable log of a task, keyed by its single-flight key: the leader writes it, every joiner replays it live.
//! @see ../../../../🗓️scheduler/🧪️tests/🛫️single-flight/task-log.json
use semio_framework_filesystem_workspace::EntryFacts;
use semio_framework_hash::sha256_hex;
use std::{fs,io::{self,Read,Seek,SeekFrom,Write},path::{Path,PathBuf}};

/// 📜 The file name of the log of the task with a key: the SHA-256 of the key in lower-case hex.
pub fn name(key:&str)->String{format!("{}.log",sha256_hex(key.as_bytes()))}

/// 📍 The path of the log of a task below the machine-local cache of a workspace.
pub fn path(workspace:&Path,key:&str)->PathBuf{workspace.join(".cache").join("f").join("task-logs").join(name(key))}

fn run_output(run_directory:Option<&Path>)->Option<PathBuf>{
    run_directory.map(|directory|directory.join("output.log"))
}

fn file_identity(file:&fs::File,path:&Path)->Option<(u64,u64)>{
    EntryFacts::from_handle(file,&path.to_string_lossy()).ok().map(|facts|facts.physical_identity())
}

fn output_identity(output:Option<&Path>)->Option<(u64,u64)>{
    let output=output?;
    file_identity(&fs::File::open(output).ok()?,output)
}

/// 🚪 Starts the log of the run the caller leads: a log of an earlier run is replaced, and when `run_directory` (`SEMIO_RUN_DIRECTORY`) holds the `output.log` of this process the log is a hard link to it, so everything the launcher forwards lands in it while it is written.
pub fn open(path:&Path,run_directory:Option<&Path>)->io::Result<()>{
    fs::create_dir_all(path.parent().ok_or(io::ErrorKind::InvalidInput)?)?;
    let _=fs::remove_file(path);
    if let Some(output)=run_output(run_directory).filter(|output|output.is_file()){
        if fs::hard_link(&output,path).is_ok(){return Ok(());}
    }
    fs::write(path,"")
}

/// 🧾 Appends text, ended by a line break, to the log of a task: the cause of a failure that no child printed.
pub fn append(path:&Path,text:&str)->io::Result<()>{
    let mut file=fs::OpenOptions::new().create(true).append(true).open(path)?;
    file.write_all(text.as_bytes())?;
    if !text.ends_with('\n'){file.write_all(b"\n")?;}
    Ok(())
}

/// 🔚 The last `lines` lines of a log text without trailing line breaks, line breaks normalized to `\n`.
pub fn tail(text:&str,lines:usize)->String{
    let text=text.replace("\r\n","\n");
    let text=text.trim_end_matches('\n');
    if text.is_empty(){return String::new();}
    let rows:Vec<&str>=text.split('\n').collect();
    rows[rows.len().saturating_sub(lines)..].join("\n")
}

/// 🧩 Splits what is read of a growing log into its complete lines and the unfinished last line, which waits for its line break.
pub fn split(pending:&str,chunk:&str)->(Vec<String>,String){
    let whole=format!("{pending}{chunk}");
    let mut parts:Vec<&str>=whole.split('\n').collect();
    let rest=parts.pop().unwrap_or("").to_owned();
    (parts.into_iter().map(|line|line.strip_suffix('\r').unwrap_or(line).to_owned()).collect(),rest)
}

/// 🔭 Follows a task log from the start, excluding the current run's own output.
pub struct Follower{path:PathBuf,output:Option<PathBuf>,own:Option<(u64,u64)>,lines:usize,offset:u64,bytes:Vec<u8>,pending:String,seen:String}

impl Follower{
    pub fn new(path:PathBuf,lines:usize,run_directory:Option<&Path>)->Self{
        let output=run_output(run_directory);
        let own=output_identity(output.as_deref());
        Self{path,output,own,lines,offset:0,bytes:Vec::new(),pending:String::new(),seen:String::new()}
    }
    /// 🔁 Starts again from the beginning of the log.
    pub fn reset(&mut self){self.offset=0;self.bytes.clear();self.pending.clear();self.seen.clear();}
    /// 📖 The complete lines appended since the previous read; the log starts again when a new leader replaced it.
    pub fn read(&mut self)->Vec<String>{
        let Ok(mut file)=fs::File::open(&self.path) else{return Vec::new()};
        if self.own.is_none(){self.own=output_identity(self.output.as_deref());}
        if self.own.is_some_and(|own|file_identity(&file,&self.path)==Some(own)){
            self.reset();
            return Vec::new();
        }
        let Ok(size)=file.metadata().map(|metadata|metadata.len()) else{return Vec::new()};
        if size<self.offset{self.reset();}
        if size==self.offset||file.seek(SeekFrom::Start(self.offset)).is_err(){return Vec::new();}
        let mut fresh=Vec::new();
        if file.take(size-self.offset).read_to_end(&mut fresh).is_err(){return Vec::new();}
        self.offset+=fresh.len() as u64;
        self.bytes.extend(fresh);
        let valid=match std::str::from_utf8(&self.bytes){Ok(_)=>self.bytes.len(),Err(error)=>error.valid_up_to()};
        let text=String::from_utf8_lossy(&self.bytes[..valid]).into_owned();
        self.bytes.drain(..valid);
        let (lines,pending)=split(&self.pending,&text);
        self.pending=pending;
        for line in &lines{self.seen.push_str(line);self.seen.push('\n');}
        let rows:Vec<&str>=self.seen.split('\n').collect();
        if rows.len()>self.lines+1{self.seen=rows[rows.len()-self.lines-1..].join("\n");}
        lines
    }
    /// 🔚 Everything still unread, the unfinished last line included.
    pub fn flush(&mut self)->Vec<String>{
        let mut lines=self.read();
        if !self.pending.is_empty(){self.seen.push_str(&self.pending);lines.push(std::mem::take(&mut self.pending));}
        lines
    }
    /// 🔚 The last lines of everything read.
    pub fn tail(&self)->String{tail(&self.seen,self.lines)}
}

#[cfg(test)]
mod tests{
    use super::*;
    use serde_json::Value;
    fn vectors()->Value{serde_json::from_str(include_str!("../../../../🗓️scheduler/🧪️tests/🛫️single-flight/task-log.json")).unwrap()}
    #[test]
    fn names_tails_and_line_splits_match_the_external_vectors(){
        let vectors=vectors();
        for row in vectors["names"].as_array().unwrap(){assert_eq!(name(row["key"].as_str().unwrap()),row["name"].as_str().unwrap());}
        for row in vectors["tails"].as_array().unwrap(){assert_eq!(tail(row["text"].as_str().unwrap(),row["lines"].as_u64().unwrap() as usize),row["tail"].as_str().unwrap());}
        let mut pending=String::new();
        let mut emitted=Vec::new();
        for chunk in vectors["chunks"]["appended"].as_array().unwrap(){
            let (lines,rest)=split(&pending,chunk.as_str().unwrap());
            emitted.push(lines);pending=rest;
        }
        assert_eq!(serde_json::to_value(&emitted).unwrap(),vectors["chunks"]["emitted"]);
        assert_eq!(vec![pending],serde_json::from_value::<Vec<String>>(vectors["chunks"]["flushed"].clone()).unwrap());
    }
    #[test]
    fn a_follower_replays_a_growing_log_through_the_hard_link_of_the_run_output_and_restarts_on_a_new_leader(){
        let base=std::env::temp_dir().join(format!("semio-task-log-{}",std::process::id()));
        let _=fs::remove_dir_all(&base);
        fs::create_dir_all(base.join("run")).unwrap();
        fs::write(base.join("run/output.log"),"first\n").unwrap();
        let log=path(&base,"k");
        open(&log,Some(&base.join("run"))).unwrap();
        let mut follower=Follower::new(log.clone(),2,None);
        assert_eq!(follower.read(),vec!["first"]);
        let raw=|text:&str|fs::OpenOptions::new().append(true).open(base.join("run/output.log")).unwrap().write_all(text.as_bytes()).unwrap();
        raw("second\nthi");
        assert_eq!(follower.read(),vec!["second"]);
        assert_eq!(follower.flush(),vec!["thi"]);
        assert_eq!(follower.tail(),"second\nthi");
        raw("rd\n");
        assert_eq!(follower.read(),vec!["rd"]);
        open(&log,None).unwrap();
        append(&log,"again").unwrap();
        assert_eq!(follower.read(),vec!["again"]);
        assert_eq!(follower.tail(),"again");
        let _=fs::remove_dir_all(&base);
    }
    #[test]
    fn replay_excludes_the_current_runs_output_by_physical_file_identity(){
        let base=std::env::temp_dir().join(format!("semio-task-replay-{}",std::process::id()));
        let _=fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();
        for row in vectors()["replay"].as_array().unwrap(){
            let directory=base.join(row["identity"].as_str().unwrap());
            fs::create_dir(&directory).unwrap();
            let output=directory.join("output.log");
            let log=directory.join("leader.log");
            let text=row["text"].as_str().unwrap();
            fs::write(&output,text).unwrap();
            let path=match row["identity"].as_str().unwrap(){
                "same-path"=>output,
                "hard-link"=>{fs::hard_link(output,&log).unwrap();log},
                "distinct-file"=>{fs::write(&log,text).unwrap();log},
                identity=>panic!("Unknown replay fixture identity {identity}"),
            };
            let mut follower=Follower::new(path,3,Some(&directory));
            assert_eq!(serde_json::to_value(follower.read()).unwrap(),row["read"],"{row}");
            assert_eq!(serde_json::to_value(follower.flush()).unwrap(),row["flush"],"{row}");
            assert_eq!(follower.tail(),row["tail"].as_str().unwrap(),"{row}");
        }
        fs::remove_dir_all(base).unwrap();
    }

}
