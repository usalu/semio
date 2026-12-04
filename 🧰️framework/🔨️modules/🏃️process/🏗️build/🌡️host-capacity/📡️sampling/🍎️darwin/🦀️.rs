//! 🍎️ Observes Darwin memory, swap, pressure, file descriptors and attached disk images.

use super::{Counters,Facts,Probe};
use std::ffi::{c_char,c_void,CStr,CString};

unsafe extern "C" {
    fn sysctlbyname(name:*const c_char,old:*mut c_void,len:*mut usize,new:*const c_void,size:usize)->i32;
    fn host_statistics64(host:u32,flavor:i32,words:*mut i32,count:*mut u32)->i32;
    fn mach_host_self()->u32;
    fn mach_port_deallocate(task:u32,port:u32)->i32;
    static mach_task_self_:u32;
    fn getpagesize()->i32;
}

fn sysctl<const N:usize>(name:&CStr)->Option<[u8;N]>{
    let mut bytes=[0;N];
    let mut count=N;
    let result=unsafe{sysctlbyname(name.as_ptr(),bytes.as_mut_ptr().cast(),&mut count,std::ptr::null(),0)};
    (result==0&&count==N).then_some(bytes)
}
fn count(name:&CStr)->Option<u64>{sysctl(name).map(u32::from_ne_bytes).map(u64::from)}

#[link(name="IOKit",kind="framework")]
unsafe extern "C" {
    fn IOServiceMatching(class:*const c_char)->*mut c_void;
    fn IOServiceGetMatchingServices(port:u32,matching:*mut c_void,iterator:*mut u32)->i32;
    fn IOIteratorNext(iterator:u32)->u32;
    fn IOIteratorIsValid(iterator:u32)->i32;
    fn IOObjectRelease(object:u32)->i32;
}

fn attached_images(cancelled:&dyn Fn()->bool)->Option<u64>{
    let reader=&super::super::SCHEMA["definitions"]["StatusReader"]["const"];
    let mut total=0;
    for class in reader["darwinImageClasses"].as_array()?{
        let class=CString::new(class.as_str()?).ok()?;
        let mut iterator=0;
        let matching=unsafe{IOServiceMatching(class.as_ptr())};
        if matching.is_null()||unsafe{IOServiceGetMatchingServices(0,matching,&mut iterator)}!=0{return None;}
        while !cancelled(){
            let device=unsafe{IOIteratorNext(iterator)};
            if device==0{break;}
            unsafe{IOObjectRelease(device)};
            total+=1;
        }
        let valid=unsafe{IOIteratorIsValid(iterator)}!=0;
        unsafe{IOObjectRelease(iterator)};
        if !valid||cancelled(){return None;}
    }
    Some(total)
}

fn images(text:&str)->u64{
    text.lines().find_map(|line|{
        let (key,value)=line.split_once(':')?;
        if key.trim_end()=="images"{value.split_whitespace().next()?.parse().ok()}else{None}
    }).unwrap_or_else(||text.lines().filter(|line|line.split_once(':').is_some_and(|(key,_)|key.trim_end()=="image-path")).count() as u64)
}

pub(super) fn facts(query:&Probe<'_>,cancelled:&dyn Fn()->bool)->Option<Facts>{
    let physical=sysctl(c"hw.memsize").map(u64::from_ne_bytes)?;
    let cores=count(c"hw.logicalcpu")?;
    let load=crate::repo_cli::host_profile::load();
    let mut statistics=[0u64;64];
    let words=statistics.as_mut_ptr().cast::<i32>();
    let mut count_words=128;
    let host=unsafe{mach_host_self()};
    let result=unsafe{host_statistics64(host,4,words,&mut count_words)};
    unsafe{mach_port_deallocate(mach_task_self_,host)};
    if result!=0||!(35..=128).contains(&count_words){return None;}
    let blocks=unsafe{std::slice::from_raw_parts(words.cast::<u32>(),count_words as usize)};
    let page_size=unsafe{getpagesize()} as u64;
    let pages=|ordinal:usize|u64::from(blocks[ordinal]);
    let free=pages(0).saturating_sub(pages(23));
    let available=Some((free+(pages(2)+pages(23)).max(pages(34)+pages(22)))*page_size);
    let compressed=Some(pages(32)*page_size);
    let traffic=Some((statistics[14]+statistics[15])*page_size);
    let swap=sysctl::<32>(c"vm.swapusage").map(|data|u64::from_ne_bytes(data[16..24].try_into().unwrap()));
    let pressure=match count(c"kern.memorystatus_vm_pressure_level")?{1=>Some("normal"),2=>Some("warn"),4=>Some("critical"),_=>None};
    let open=count(c"kern.num_files");
    let open_max=count(c"kern.maxfiles");
    if cancelled(){return None;}
    let images=attached_images(cancelled).or_else(||if cancelled(){None}else{query("/usr/bin/hdiutil",&["info"]).as_deref().map(images)});
    let counters=Counters{available,compressed,swap,traffic,pressure,open,open_max,images,..Default::default()};
    Some(Facts{physical,cores,load,counters,platform:"darwin"})
}
