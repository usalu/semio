//! 🧮️ Original arithmetic operators read their actual number inputs and answer one number or one static localized refusal.
//!
//! 🔗️ [IEEE 754](https://en.wikipedia.org/wiki/IEEE_754)
use super::geometry_read;
use semio_s_artifact_procedural_3d_geometry_inputs::WidgetInputs;
use semio_s_artifact_procedural_3d_geometry_value::{FaultText,GeometryValue};
use semio_framework_value::ValueError;

const POLE_TOLERANCE:f64=1e-12;
const REFUSALS:[(&str,&str,&str,&str);6]=[
 ("generation3d.geometry.math-overflow","","The result is too large to be represented.","Das Ergebnis ist zu groß, um dargestellt zu werden."),
 ("generation3d.geometry.division-by-zero","b","The divisor must not be zero.","Der Divisor darf nicht null sein."),
 ("generation3d.geometry.math-domain","base","The base has no real power for this exponent.","Die Basis hat für diesen Exponenten keine reelle Potenz."),
 ("generation3d.geometry.math-domain","value","The square root of a negative number is not real.","Die Quadratwurzel einer negativen Zahl ist nicht reell."),
 ("generation3d.geometry.math-domain","angle","The tangent is undefined at a quarter turn.","Der Tangens ist bei einer Vierteldrehung nicht definiert."),
 ("generation3d.geometry.math-range","lower","The lower limit must not exceed the upper limit.","Die untere Grenze darf die obere Grenze nicht überschreiten."),
];

/// 🧮️ Every math.arithmetic operator whose actual result is one number.
#[derive(Clone,Copy)]
pub enum Arith{Add,Subtract,Multiply,Divide,Modulo,Power,Negate,Absolute,SquareRoot,Minimum,Maximum,Clamp,Interpolate,Sine,Cosine,Tangent}
semio_framework_value::artifact_retire_leaf!(Arith);

impl Arith{
 /// 🏷️ The catalogue kind of one operator.
 pub fn of(kind:&str)->Option<Self>{Some(match kind{"math.add"=>Self::Add,"math.subtract"=>Self::Subtract,"math.multiply"=>Self::Multiply,"math.divide"=>Self::Divide,"math.modulo"=>Self::Modulo,"math.power"=>Self::Power,"math.negate"=>Self::Negate,"math.absolute"=>Self::Absolute,"math.squareRoot"=>Self::SquareRoot,"math.minimum"=>Self::Minimum,"math.maximum"=>Self::Maximum,"math.clamp"=>Self::Clamp,"math.interpolate"=>Self::Interpolate,"math.sine"=>Self::Sine,"math.cosine"=>Self::Cosine,"math.tangent"=>Self::Tangent,_=>return None})}
}

/// 🧾️ The static refusal text of one refusal ordinal (one-based).
pub fn refusal_text(refusal:u8)->FaultText<'static>{let(code,port,en,de)=REFUSALS[usize::from(refusal)-1];FaultText::new(code,&[en],&[de],(!port.is_empty()).then_some(port))}

/// 🪜️ Answers the number, or the one-based refusal ordinal when the operation is outside its domain.
pub fn apply(op:Arith,inputs:&WidgetInputs)->Result<Result<GeometryValue,u8>,ValueError>{
 let number=|port:&str|geometry_read::number(inputs,port);
 let finite=|value:f64|if value.is_finite(){Ok(GeometryValue::Number(value))}else{Err(1)};
 Ok(match op{
  Arith::Add=>finite(number("a")?+number("b")?),
  Arith::Subtract=>finite(number("a")?-number("b")?),
  Arith::Multiply=>finite(number("a")?*number("b")?),
  Arith::Divide=>{let(a,b)=(number("a")?,number("b")?);if b==0.0{Err(2)}else{finite(a/b)}}
  Arith::Modulo=>{let(a,b)=(number("a")?,number("b")?);if b==0.0{Err(2)}else{finite(a%b)}}
  Arith::Power=>{let(base,exponent)=(number("base")?,number("exponent")?);let result=base.powf(exponent);if result.is_nan()||(base==0.0&&exponent<0.0){Err(3)}else{finite(result)}}
  Arith::Negate=>Ok(GeometryValue::Number(0.0-number("value")?)),
  Arith::Absolute=>Ok(GeometryValue::Number(number("value")?.abs())),
  Arith::SquareRoot=>{let value=number("value")?;if value<0.0{Err(4)}else{Ok(GeometryValue::Number(value.sqrt()))}}
  Arith::Minimum=>Ok(GeometryValue::Number(number("a")?.min(number("b")?))),
  Arith::Maximum=>Ok(GeometryValue::Number(number("a")?.max(number("b")?))),
  Arith::Clamp=>{let(value,lower,upper)=(number("value")?,number("lower")?,number("upper")?);if lower>upper{Err(6)}else{Ok(GeometryValue::Number(value.clamp(lower,upper)))}}
  Arith::Interpolate=>{let(a,b,t)=(number("a")?,number("b")?,number("t")?);finite((1.0-t)*a+t*b)}
  Arith::Sine=>finite(number("angle")?.sin()),
  Arith::Cosine=>finite(number("angle")?.cos()),
  Arith::Tangent=>{let angle=number("angle")?;if angle.cos().abs()<POLE_TOLERANCE{Err(5)}else{finite(angle.tan())}}
 })
}
