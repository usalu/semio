#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Mode {
    Text,
    Json,
    Summary,
    Charges,
    PressureHistory,
}

impl Mode {
    pub(super) fn estimate_store<T>(self, read: impl FnOnce() -> T) -> Option<T> {
        (self == Self::Json).then(read)
    }
}

pub(super) fn status_arguments(args:&[String])->Option<Mode> {
    let mut args=args.iter().map(String::as_str);
    let mut positional=Vec::new();
    let mut tool=false;
    while let Some(word)=args.next() {
        match word {
            "--language" if matches!(args.next(),Some("en"|"de"))=>{},
            "--language=en"|"--language=de"=>{},
            "--tool=semio" if positional.is_empty()&&!tool=>tool=true,
            "--tool" if positional.is_empty()&&!tool=>{
                if args.next()!=Some("semio"){return None;}
                tool=true;
            }
            word=>positional.push(word),
        }
    }
    match positional.as_slice() {
        ["capacity","status"]=>Some(Mode::Text),
        ["capacity","status","--json"]=>Some(Mode::Json),
        ["capacity","status","--summary","--json"]|["capacity","status","--json","--summary"]=>Some(Mode::Summary),
        ["capacity","status","--charges","--json"]|["capacity","status","--json","--charges"]=>Some(Mode::Charges),
        ["capacity","status","--pressure-history"]=>Some(Mode::PressureHistory),
        _=>None,
    }
}
