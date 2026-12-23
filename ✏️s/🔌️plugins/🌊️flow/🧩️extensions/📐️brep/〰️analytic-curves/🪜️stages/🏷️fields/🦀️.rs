//! 🏷️ The typed field stream of a published result.

/// 💬️ The value of a geometry query, published field by field as a typed dictionary.
pub enum QueryOutput {
    Coordinates(&'static str, [f64; 3]),
    Number(f64),
    Projection {u:f64,v:Option<f64>,point:[f64;3],distance:f64},
    Text,
    Label { digits: [u8; 20], start: usize },
}

impl QueryOutput {
    pub fn label(mut label: u64) -> Self {
        let mut digits = [b'0'; 20];
        let mut start = digits.len() - 1;
        while label > 9 {
            digits[start] = b'0' + (label % 10) as u8;
            label /= 10;
            start -= 1;
        }
        digits[start] = b'0' + label as u8;
        Self::Label { digits, start }
    }

    pub fn field(&self, channel: &'static str, index: usize) -> Option<(&'static str, Field<'_>)> {
        if let Self::Projection{u,v,point,distance}=self {
            if index<3{return scalar_field(channel,*u,index);}
            let mut index=index-3;
            if let Some(v)=v{
                if index<3{return scalar_field("v",*v,index);}
                index-=3;
            }
            if index<5{return coordinate_field("pointOut","point",*point,index);}
            return scalar_field("distance",*distance,index-5);
        }
        match (self, index) {
            (Self::Coordinates(schema,axes),index)=>coordinate_field(channel,*schema,*axes,index),
            (Self::Number(value),index)=>scalar_field(channel,*value,index),
            (Self::Label { .. }|Self::Text, 0) => Some(("$schema", Field::Text("text"))),
            (Self::Text,1)=>Some(("value",Field::OwnedText)),
            (Self::Label { digits, start }, 1) => Some(("value", Field::Text(std::str::from_utf8(&digits[*start..]).expect("decimal label contains only ASCII digits")))),
            (_, 2) => Some((channel, Field::Payload)),
            _ => None,
        }
    }
}

fn scalar_field(channel:&'static str,value:f64,index:usize)->Option<(&'static str,Field<'static>)>{
    match index{
        0=>Some(("$schema",Field::Text("number"))),
        1=>Some(("value",Field::Decimal(value))),
        2=>Some((channel,Field::Payload)),
        _=>None,
    }
}

fn coordinate_field(channel:&'static str,schema:&'static str,point:[f64;3],index:usize)->Option<(&'static str,Field<'static>)>{
    match index{
        0=>Some(("$schema",Field::Text(schema))),
        1..=3=>Some((["x","y","z"][index-1],Field::Decimal(point[index-1]))),
        4=>Some((channel,Field::Payload)),
        _=>None,
    }
}

#[derive(Clone, Copy)]
/// 🧩️ One entry of a published result dictionary.
pub enum Field<'a> {
    Text(&'a str),
    OwnedText,
    Decimal(f64),
    Flag(bool),
    Wrap,
    Payload,
    SectionMember,
    SectionSchema,
    SectionPayload,
}

impl<'a> Field<'a> {
    pub fn text(self) -> Option<&'a str> {
        match self {
            Self::Text(text) => Some(text),
            Self::SectionSchema => Some("list"),
            _ => None,
        }
    }
}
