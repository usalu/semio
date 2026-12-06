//! 🎛 Selects the actual controller hierarchy on unified and hybrid Linux hosts.

pub(super) fn group<'a>(membership:&'a str,controller:&str)->Option<(String,&'a str)>{
    membership.lines().filter_map(|line|{
        let mut fields=line.splitn(3,':');
        let number=fields.next()?;
        let devices=fields.next()?;
        let path=fields.next()?;
        if controller.is_empty()&&number=="0"&&devices.is_empty(){Some(("/sys/fs/cgroup".into(),path))}
        else if devices.split(',').any(|device|device==controller){Some((format!("/sys/fs/cgroup/{}",if controller=="memory"{"memory"}else{devices}),path))}else{None}
    }).next()
}
pub(super) fn cpu_group(membership: &str) -> Option<(String,&str)> {
    group(membership,"cpu").or_else(||group(membership,""))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    #[test]
    fn cpu_membership_matches_hybrid_vectors() {
        let cases: Value = serde_json::from_str(include_str!("../../../🧪️tests/📡️sampling/🐧️linux/🧫️fixtures/cpu-controller.json")).unwrap();
        for row in cases.as_array().unwrap() {
            let (base,path) = cpu_group(row["membership"].as_str().unwrap()).unwrap();
            assert_eq!(base, row["base"].as_str().unwrap());
            assert_eq!(path, row["path"].as_str().unwrap());
        }
    }
}
